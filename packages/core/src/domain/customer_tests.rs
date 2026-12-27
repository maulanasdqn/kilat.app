use super::*;

fn build_account(steps: &[CustomerStep]) -> NewAccount {
    NewAccount {
        email: Some("ana@example.com".to_string()),
        created_at: DateTime::UNIX_EPOCH,
        seen_at: None,
        trial_ends_at: None,
        steps: steps.to_vec(),
    }
}

fn build_plan(status: BillingStatus) -> CustomerPlan {
    CustomerPlan {
        plan: PlanKind::Pro,
        status,
        created_at: DateTime::UNIX_EPOCH,
        ends_at: DateTime::UNIX_EPOCH + Duration::days(30),
        trial_ends_at: None,
    }
}

#[test]
fn count_steps_in_order() {
    let accounts = [
        build_account(&[CustomerStep::SignedUp]),
        build_account(&CustomerStep::ALL[..2]),
        build_account(&CustomerStep::ALL[..2]),
        build_account(&CustomerStep::ALL[..4]),
        build_account(&CustomerStep::ALL),
        build_account(&[CustomerStep::Brand, CustomerStep::Paid]),
    ];
    let steps = count_steps(&accounts);
    let counts: Vec<usize> = steps.iter().map(|row| row.count).collect();
    assert_eq!(counts, [6, 5, 3, 3, 2]);
    let loss = find_biggest_loss(&steps);
    let wanted = StepCount {
        step: CustomerStep::Brand,
        count: 2,
    };
    assert_eq!(loss, Some(wanted));
    let early = build_account(&[CustomerStep::Brand, CustomerStep::Paid]);
    assert_eq!(early.find_last_step(), CustomerStep::Paid);
}

#[test]
fn show_first_big_loss() {
    let accounts = [
        build_account(&[]),
        build_account(&CustomerStep::ALL[..3]),
        build_account(&CustomerStep::ALL),
    ];
    let loss = find_biggest_loss(&count_steps(&accounts));
    assert_eq!(loss.map(|loss| loss.step), Some(CustomerStep::SignedUp));
    let all = [build_account(&CustomerStep::ALL)];
    assert_eq!(find_biggest_loss(&count_steps(&all)), None);
    assert_eq!(find_biggest_loss(&count_steps(&[])), None);
}

#[test]
fn read_end_of_trial() {
    let mut account = build_account(&[]);
    let day = |days| DateTime::UNIX_EPOCH + Duration::days(days);
    assert!(account.is_in_trial(14, day(13)));
    assert!(!account.is_in_trial(14, day(14)));
    account.trial_ends_at = Some(day(20));
    assert!(account.is_in_trial(14, day(19)));
    account.steps = vec![CustomerStep::Paid];
    assert!(!account.is_in_trial(14, day(1)));
}

#[test]
fn count_plans_with_payment() {
    let day = |days| DateTime::UNIX_EPOCH + Duration::days(days);
    let ended = build_plan(BillingStatus::Ended);
    assert!(ended.is_open_at(day(29)));
    assert!(!ended.is_open_at(day(30)));
    let mut open = build_plan(BillingStatus::Active);
    assert!(open.is_open_at(day(90)));
    assert!(!open.is_open_at(day(0)));
    open.trial_ends_at = Some(day(14));
    assert!(!open.is_open_at(day(10)));
    assert!(!build_plan(BillingStatus::Incomplete).is_open_at(day(10)));
}
