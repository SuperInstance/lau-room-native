# Changelog

## 0.2.0

- Breaking: `beam_in` returns `Result<RoomContext, RoomError>` and refuses an occupied room or an empty id. `beam_out` returns `Result<(), RoomError>` and refuses anyone but the occupant.
- The energy budget now counts actions of the current session; before, it could be overspent without limit until beam out.
- A budget that is not a finite number runs nothing.
- Default displays no longer report a status nobody measured ("All systems nominal", "GREEN", "All clear").
- The override help file no longer says two-factor confirmation is required; nothing checks it.
- State and parameter lines are listed in key order.
