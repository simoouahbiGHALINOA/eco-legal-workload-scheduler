use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkItem {
    pub id: String,
    pub matter_id: String,
    pub due_day: i32,
    pub priority: u32,
    pub effort: u32,
    pub dependencies: Vec<String>,
    pub exclusive_resources: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanningWindow {
    pub start_day: i32,
    pub days: u32,
    pub daily_capacity: u32,
    pub completed_dependencies: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub item_id: String,
    pub matter_id: String,
    pub day: i32,
    pub capacity_used: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeferredItem {
    pub item_id: String,
    pub reason: DeferredReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeferredReason {
    DeadlineBeforeWindow,
    DeadlineOutsideWindow,
    DependencyNotScheduled,
    EffortExceedsDailyCapacity,
    NoConflictFreeCapacity,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    pub assignments: Vec<Assignment>,
    pub deferred: Vec<DeferredItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleError {
    EmptyIdentifier,
    DuplicateIdentifier,
    ZeroWindow,
    ZeroCapacity,
    ZeroEffort,
    DuplicateDependency,
    SelfDependency,
    UnknownDependency,
    DuplicateResource,
    DayRangeOverflow,
}

pub fn schedule(items: &[WorkItem], window: &PlanningWindow) -> Result<Schedule, ScheduleError> {
    if window.days == 0 {
        return Err(ScheduleError::ZeroWindow);
    }
    if window.daily_capacity == 0 {
        return Err(ScheduleError::ZeroCapacity);
    }
    let end_day = window
        .start_day
        .checked_add(i32::try_from(window.days).map_err(|_| ScheduleError::DayRangeOverflow)?)
        .ok_or(ScheduleError::DayRangeOverflow)?;

    let mut by_id = BTreeMap::new();
    for item in items {
        if item.id.trim().is_empty() || item.matter_id.trim().is_empty() {
            return Err(ScheduleError::EmptyIdentifier);
        }
        if by_id.insert(item.id.as_str(), item).is_some() {
            return Err(ScheduleError::DuplicateIdentifier);
        }
        if item.effort == 0 {
            return Err(ScheduleError::ZeroEffort);
        }
        let mut dependencies = BTreeSet::new();
        for dependency in &item.dependencies {
            if dependency.trim().is_empty() {
                return Err(ScheduleError::EmptyIdentifier);
            }
            if dependency == &item.id {
                return Err(ScheduleError::SelfDependency);
            }
            if !dependencies.insert(dependency) {
                return Err(ScheduleError::DuplicateDependency);
            }
        }
        let mut resources = BTreeSet::new();
        for resource in &item.exclusive_resources {
            if resource.trim().is_empty() {
                return Err(ScheduleError::EmptyIdentifier);
            }
            if !resources.insert(resource) {
                return Err(ScheduleError::DuplicateResource);
            }
        }
    }

    let completed: BTreeSet<&str> = window
        .completed_dependencies
        .iter()
        .map(String::as_str)
        .collect();
    if completed.len() != window.completed_dependencies.len() {
        return Err(ScheduleError::DuplicateIdentifier);
    }
    for id in &window.completed_dependencies {
        if id.trim().is_empty() {
            return Err(ScheduleError::EmptyIdentifier);
        }
    }
    for item in items {
        for dependency in &item.dependencies {
            if !completed.contains(dependency.as_str()) && !by_id.contains_key(dependency.as_str())
            {
                return Err(ScheduleError::UnknownDependency);
            }
        }
    }

    let mut assignments = Vec::new();
    let mut scheduled_day = BTreeMap::new();
    let mut pending: BTreeSet<&str> = items.iter().map(|item| item.id.as_str()).collect();

    for day in window.start_day..end_day {
        let mut remaining = window.daily_capacity;
        let mut used_resources = BTreeSet::new();
        let mut candidates: Vec<&WorkItem> = items
            .iter()
            .filter(|item| {
                pending.contains(item.id.as_str())
                    && item.due_day >= day
                    && item.dependencies.iter().all(|dependency| {
                        completed.contains(dependency.as_str())
                            || scheduled_day
                                .get(dependency.as_str())
                                .is_some_and(|dependency_day| *dependency_day < day)
                    })
            })
            .collect();
        candidates.sort_by(|left, right| {
            left.due_day
                .cmp(&right.due_day)
                .then_with(|| right.priority.cmp(&left.priority))
                .then_with(|| left.id.cmp(&right.id))
        });

        for item in candidates {
            if item.effort > remaining
                || item
                    .exclusive_resources
                    .iter()
                    .any(|resource| used_resources.contains(resource.as_str()))
            {
                continue;
            }
            remaining -= item.effort;
            used_resources.extend(item.exclusive_resources.iter().map(String::as_str));
            pending.remove(item.id.as_str());
            scheduled_day.insert(item.id.as_str(), day);
            assignments.push(Assignment {
                item_id: item.id.clone(),
                matter_id: item.matter_id.clone(),
                day,
                capacity_used: item.effort,
            });
        }
    }

    let deferred = items
        .iter()
        .filter(|item| pending.contains(item.id.as_str()))
        .map(|item| {
            let reason = if item.due_day < window.start_day {
                DeferredReason::DeadlineBeforeWindow
            } else if item.due_day >= end_day {
                DeferredReason::DeadlineOutsideWindow
            } else if item.dependencies.iter().any(|dependency| {
                !completed.contains(dependency.as_str())
                    && !scheduled_day.contains_key(dependency.as_str())
            }) {
                DeferredReason::DependencyNotScheduled
            } else if item.effort > window.daily_capacity {
                DeferredReason::EffortExceedsDailyCapacity
            } else {
                DeferredReason::NoConflictFreeCapacity
            };
            DeferredItem {
                item_id: item.id.clone(),
                reason,
            }
        })
        .collect();

    Ok(Schedule {
        assignments,
        deferred,
    })
}

#[cfg(test)]
mod tests {
    use super::{DeferredReason, PlanningWindow, ScheduleError, WorkItem, schedule};

    fn item(
        id: &str,
        matter_id: &str,
        due_day: i32,
        priority: u32,
        effort: u32,
        dependencies: &[&str],
        resources: &[&str],
    ) -> WorkItem {
        WorkItem {
            id: id.into(),
            matter_id: matter_id.into(),
            due_day,
            priority,
            effort,
            dependencies: dependencies.iter().map(|value| (*value).into()).collect(),
            exclusive_resources: resources.iter().map(|value| (*value).into()).collect(),
        }
    }

    fn window(days: u32, capacity: u32) -> PlanningWindow {
        PlanningWindow {
            start_day: 10,
            days,
            daily_capacity: capacity,
            completed_dependencies: Vec::new(),
        }
    }

    #[test]
    fn orders_by_deadline_then_priority_and_respects_capacity() {
        let result = schedule(
            &[
                item("later", "matter-b", 10, 0, 2, &[], &[]),
                item("lower-priority", "matter-a", 10, 1, 2, &[], &[]),
                item("urgent", "matter-c", 10, 8, 2, &[], &[]),
            ],
            &window(2, 4),
        )
        .expect("valid schedule");
        assert_eq!(result.assignments[0].item_id, "urgent");
        assert_eq!(result.assignments[0].day, 10);
        assert_eq!(result.assignments[1].item_id, "lower-priority");
        assert_eq!(result.assignments[1].day, 10);
        assert_eq!(result.deferred[0].item_id, "later");
        assert_eq!(
            result.deferred[0].reason,
            DeferredReason::NoConflictFreeCapacity
        );
    }

    #[test]
    fn dependencies_run_on_a_later_day_and_completed_dependencies_are_honored() {
        let mut plan = window(3, 4);
        plan.completed_dependencies.push("already-done".into());
        let result = schedule(
            &[
                item("filing", "matter-a", 12, 1, 1, &["review"], &[]),
                item("review", "matter-a", 12, 1, 1, &["already-done"], &[]),
            ],
            &plan,
        )
        .expect("valid schedule");
        assert_eq!(result.assignments[0].item_id, "review");
        assert_eq!(result.assignments[0].day, 10);
        assert_eq!(result.assignments[1].item_id, "filing");
        assert_eq!(result.assignments[1].day, 11);
    }

    #[test]
    fn exclusive_resources_conflict_within_a_day_but_are_available_next_day() {
        let result = schedule(
            &[
                item("hearing-prep", "matter-a", 11, 2, 2, &[], &["courtroom-1"]),
                item("deposition", "matter-b", 11, 1, 2, &[], &["courtroom-1"]),
            ],
            &window(2, 4),
        )
        .expect("valid schedule");
        assert_eq!(result.assignments[0].day, 10);
        assert_eq!(result.assignments[1].day, 11);
    }

    #[test]
    fn identifies_deadline_dependency_and_effort_constraints() {
        let result = schedule(
            &[
                item("late", "matter-a", 9, 1, 1, &[], &[]),
                item("oversized", "matter-b", 10, 1, 5, &[], &[]),
                item("blocked", "matter-c", 11, 1, 1, &["cycle"], &[]),
                item("cycle", "matter-c", 11, 1, 1, &["blocked"], &[]),
            ],
            &window(2, 4),
        )
        .expect("valid dependency graph, even if cyclic");
        assert_eq!(
            result.deferred[0].reason,
            DeferredReason::DeadlineBeforeWindow
        );
        assert_eq!(
            result.deferred[1].reason,
            DeferredReason::EffortExceedsDailyCapacity
        );
        assert_eq!(
            result.deferred[2].reason,
            DeferredReason::DependencyNotScheduled
        );
        assert_eq!(
            result.deferred[3].reason,
            DeferredReason::DependencyNotScheduled
        );
    }

    #[test]
    fn rejects_invalid_and_unknown_dependencies() {
        let mut invalid = item("task", "matter", 10, 1, 1, &[], &[]);
        invalid.dependencies.push("missing".into());
        assert_eq!(
            schedule(&[invalid], &window(1, 1)),
            Err(ScheduleError::UnknownDependency)
        );
        assert_eq!(schedule(&[], &window(0, 1)), Err(ScheduleError::ZeroWindow));
    }
}
