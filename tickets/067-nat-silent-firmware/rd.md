# 067 - Wi-Fi NAT: TCP flow to a silent firmware never ends

- Status: in-progress
- Difficulty: easy (one file, unit tests)
- Task: none
- Requested by: Henry (standing order, WORKFLOW.md "Cleanup ticket": bug found by 065)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/067-nat-silent-firmware
- Merge into: dev
- Needs: none
- Related: 025, 065 (finding F4)
- Decision: none
- Version impact: Z

## Goal

`bridge = "nat"`: when the firmware stops answering (reset, out of range,
Wi-Fi off), `Gateway` in `bridge/src/wifi/net.rs` repeats the oldest segment
every 200 ms without a limit. The flow, its host socket and the 1 ms poll stay
until the end of the run. Repro (065, scratch test, 2026-12-19): SYN from the
firmware, then silence: 18000 frames in one simulated hour, flow still open.
Same with a finished handshake and 5 bytes from the host never acknowledged.

Real TCP stacks give up after a limited number of repeats.

## Requirements

- R1: After a fixed number of repeats without a new ACK the flow ends: host
  socket closed, flow removed, no more frames and no more polls for it.
- R2: A new ACK from the firmware resets the count.
- R3: SYN-ACK, data and FIN count the same way.

## Edge cases and errors

- Link loss shorter than the limit: the transfer goes on, no byte lost or
  doubled.
- Open flow without unacknowledged data: stays open (TCP has no idle limit).
- Same ports again after the flow ended: new connection works.

## Affected areas

- `bridge/src/wifi/net.rs`, `docs/wifi.md` (limit).

## Out of scope

- UDP flows (30 s idle limit exists), other retransmission behaviour.

## Decisions and assumptions

- 2026-12-19: found by 065. Number of repeats and back-off: decide in the
  ticket, record in SUMMARY.
