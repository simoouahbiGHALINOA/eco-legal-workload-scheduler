# Architecture

## Domain and boundaries

The public API accepts `WorkItem` records linked to opaque matter IDs and a `PlanningWindow`. Work is measured in integer capacity units; each item is placed on a single day. Callers normalize local/jurisdictional deadlines to integer day numbers and provide already-completed dependency IDs. Calendar rules, attorney assignment, ethical conflict checks, and client information are intentionally outside this core scheduler.

## Scheduling algorithm

The planner validates IDs, positive capacity/effort, dependency references, and resource labels before creating a plan. It scans the window chronologically. On each day it selects ready items (dependencies completed on a strictly earlier day), ranking them by earliest due day, descending priority, then ID. It assigns an item only when remaining capacity is sufficient and none of its exclusive resources is already used that day. Unplaced items include an explicit deferral reason. Cycles are not silently reordered: their items remain deferred as dependency-blocked.

The runtime and memory cost are bounded by the planning-window length, item count, and dependency/resource counts; this in-memory library does not persist matter records.

## Data handling

Keep client names, pleadings, and privileged materials out of item IDs and logs. The caller should use opaque matter/task references and enforce authorization and jurisdiction-specific rules at its application boundary.