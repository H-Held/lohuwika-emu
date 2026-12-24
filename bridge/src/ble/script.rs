// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Script of a simulated phone: JSON lines, one step per line. Empty lines
//! and lines that start with `#` are skipped. Format: `docs/ble.md`.

use crate::hex::unhex;
use crate::protocol::item::{Item, from_json};

/// Attribute type: 2 or 16 bytes, little endian as on the air.
pub type Uuid = Vec<u8>;

#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// Scans for `seconds`, logs every device.
    Scan {
        seconds: f64,
    },
    /// Scans for the device `name` and connects.
    Connect {
        name: String,
        seconds: f64,
    },
    Disconnect,
    Read {
        uuid: Uuid,
    },
    Write {
        uuid: Uuid,
        value: Vec<u8>,
        response: bool,
    },
    /// Notifications, or indications if the characteristic has only those.
    Subscribe {
        uuid: Uuid,
    },
    /// Waits until `count` notifications came since the last such step.
    WaitNotify {
        count: u64,
        seconds: f64,
    },
    WaitDisconnect {
        seconds: f64,
    },
    Wait {
        ms: f64,
    },
    Move {
        position: [f64; 3],
    },
}

/// Longest time in a script, s. Keeps every time in ps in range.
const MAX_SECONDS: f64 = 86_400.0;

struct Fields(Vec<(String, Item)>);

impl Fields {
    fn take(&mut self, key: &str) -> Option<Item> {
        let at = self.0.iter().position(|(name, _)| name == key)?;
        Some(self.0.remove(at).1)
    }

    fn text(&mut self, key: &str) -> Result<String, String> {
        match self.take(key) {
            Some(Item::Text(text)) if !text.is_empty() => Ok(text),
            Some(_) => Err(format!("'{key}' must be a non-empty string")),
            None => Err(format!("missing '{key}'")),
        }
    }

    fn number(&mut self, key: &str, default: Option<f64>, max: f64) -> Result<f64, String> {
        let value = match self.take(key) {
            Some(Item::Int(n)) => n as f64,
            Some(Item::Float(x)) => x,
            Some(_) => return Err(format!("'{key}' must be a number")),
            None => return default.ok_or_else(|| format!("missing '{key}'")),
        };
        if value > 0.0 && value <= max {
            Ok(value)
        } else {
            Err(format!("'{key}' must be above 0 and at most {max}"))
        }
    }

    fn seconds(&mut self, default: Option<f64>) -> Result<f64, String> {
        self.number("timeout_s", default, MAX_SECONDS)
    }

    fn uuid(&mut self) -> Result<Uuid, String> {
        let text = self.text("char")?;
        let digits: String = text.chars().filter(|c| *c != '-').collect();
        match unhex(&digits) {
            Some(mut bytes) if matches!(bytes.len(), 2 | 16) => {
                bytes.reverse();
                Ok(bytes)
            }
            _ => Err(format!("'{text}' is no 16 or 128 bit UUID")),
        }
    }
}

fn step(item: Item) -> Result<Step, String> {
    let Item::Map(map) = item else {
        return Err("not a JSON object".to_string());
    };
    let mut f = Fields(map);
    let op = f.text("op")?;
    let step = match op.as_str() {
        "scan" => Step::Scan {
            seconds: f.seconds(Some(1.0))?,
        },
        "connect" => Step::Connect {
            name: f.text("name")?,
            seconds: f.seconds(Some(10.0))?,
        },
        "disconnect" => Step::Disconnect,
        "read" => Step::Read { uuid: f.uuid()? },
        "write" => {
            let uuid = f.uuid()?;
            let text = f.text("value")?;
            let value = unhex(&text)
                .filter(|v| v.len() <= 244)
                .ok_or_else(|| format!("value '{text}' is no hex text of 1 to 244 bytes"))?;
            let response = match f.take("response") {
                None => true,
                Some(Item::Bool(response)) => response,
                Some(_) => return Err("'response' must be true or false".to_string()),
            };
            Step::Write {
                uuid,
                value,
                response,
            }
        }
        "subscribe" => Step::Subscribe { uuid: f.uuid()? },
        "wait_notify" => Step::WaitNotify {
            count: f.number("count", Some(1.0), 1e6)?.ceil() as u64,
            seconds: f.seconds(Some(10.0))?,
        },
        "wait_disconnect" => Step::WaitDisconnect {
            seconds: f.seconds(Some(10.0))?,
        },
        "wait" => Step::Wait {
            ms: f.number("ms", None, MAX_SECONDS * 1000.0)?,
        },
        "move" => {
            let Some(Item::List(list)) = f.take("position") else {
                return Err("'position' must be [x, y, z] in m".to_string());
            };
            let values: Vec<f64> = list
                .iter()
                .filter_map(|item| match item {
                    Item::Int(n) => Some(*n as f64),
                    Item::Float(x) => Some(*x),
                    _ => None,
                })
                .collect();
            let limit = crate::radio::POSITION_LIMIT_M;
            match <[f64; 3]>::try_from(values) {
                Ok(position) if list.len() == 3 && position.iter().all(|v| v.abs() <= limit) => {
                    Step::Move { position }
                }
                _ => return Err("'position' must be [x, y, z] in m".to_string()),
            }
        }
        other => return Err(format!("unknown op '{other}'")),
    };
    match f.0.first() {
        Some((key, _)) => Err(format!("unknown key '{key}' for op '{op}'")),
        None => Ok(step),
    }
}

/// Steps of `text`, or (line, reason) of the first error.
pub fn parse(text: &str) -> Result<Vec<Step>, (usize, String)> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut steps = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let item =
            from_json(line.as_bytes()).map_err(|error| (index + 1, error.detail().to_string()))?;
        steps.push(step(item).map_err(|reason| (index + 1, reason))?);
    }
    Ok(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_is_read() {
        let text = r#"
# phone
{"op":"scan","timeout_s":2}
{"op":"connect","name":"sensor"}
{"op":"read","char":"2a19"}
{"op":"write","char":"0000fff2-0000-1000-8000-00805f9b34fb","value":"2aff","response":false}
{"op":"subscribe","char":"fff1"}
{"op":"wait_notify","count":10,"timeout_s":20}
{"op":"wait","ms":1.5}
{"op":"move","position":[1,2.5,-3]}
{"op":"wait_disconnect"}
{"op":"disconnect"}
"#;
        let steps = parse(text).unwrap();
        assert_eq!(steps.len(), 10);
        assert_eq!(
            steps[1],
            Step::Connect {
                name: "sensor".to_string(),
                seconds: 10.0
            }
        );
        assert_eq!(
            steps[2],
            Step::Read {
                uuid: vec![0x19, 0x2a]
            }
        );
        let Step::Write {
            uuid,
            value,
            response,
        } = &steps[3]
        else {
            panic!("{:?}", steps[3]);
        };
        assert_eq!((uuid.len(), uuid[12], uuid[13]), (16, 0xf2, 0xff));
        assert_eq!((value.as_slice(), *response), (&[0x2a, 0xff][..], false));
        assert_eq!(
            steps[7],
            Step::Move {
                position: [1.0, 2.5, -3.0]
            }
        );
    }

    #[test]
    fn errors_name_line_and_reason() {
        let cases = [
            ("{", "not valid JSON"),
            ("[1]", "not a JSON object"),
            ("{}", "missing 'op'"),
            (r#"{"op":"fly"}"#, "unknown op 'fly'"),
            (r#"{"op":"connect"}"#, "missing 'name'"),
            (
                r#"{"op":"connect","name":"a","timeout_s":0}"#,
                "'timeout_s' must be above 0 and at most 86400",
            ),
            (
                r#"{"op":"read","char":"2a1"}"#,
                "'2a1' is no 16 or 128 bit UUID",
            ),
            (
                r#"{"op":"write","char":"2a19","value":"xy"}"#,
                "value 'xy' is no hex text of 1 to 244 bytes",
            ),
            (
                r#"{"op":"move","position":[1,2]}"#,
                "'position' must be [x, y, z] in m",
            ),
            (
                r#"{"op":"disconnect","now":true}"#,
                "unknown key 'now' for op 'disconnect'",
            ),
        ];
        for (line, reason) in cases {
            assert_eq!(
                parse(&format!("# first\n{line}\n")),
                Err((2, reason.to_string())),
                "{line}"
            );
        }
    }
}
