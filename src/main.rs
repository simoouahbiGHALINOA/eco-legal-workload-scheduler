use eco_legal_workload_scheduler::{PlanningWindow, WorkItem, schedule};

fn main() {
    let items = [
        WorkItem {
            id: "prepare-motion".into(),
            matter_id: "matter-1042".into(),
            due_day: 20415,
            priority: 8,
            effort: 3,
            dependencies: vec!["review-record".into()],
            exclusive_resources: vec!["briefing-team-a".into()],
        },
        WorkItem {
            id: "review-record".into(),
            matter_id: "matter-1042".into(),
            due_day: 20415,
            priority: 5,
            effort: 2,
            dependencies: Vec::new(),
            exclusive_resources: vec!["briefing-team-a".into()],
        },
    ];
    let window = PlanningWindow {
        start_day: 20413,
        days: 5,
        daily_capacity: 6,
        completed_dependencies: Vec::new(),
    };
    match schedule(&items, &window) {
        Ok(result) => {
            for assignment in result.assignments {
                println!(
                    "{} (matter {}) scheduled for day {} using {} capacity units",
                    assignment.item_id,
                    assignment.matter_id,
                    assignment.day,
                    assignment.capacity_used
                );
            }
            for deferred in result.deferred {
                println!("{} deferred: {:?}", deferred.item_id, deferred.reason);
            }
        }
        Err(error) => {
            eprintln!("schedule validation failed: {error:?}");
            std::process::exit(1);
        }
    }
}
