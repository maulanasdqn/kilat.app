use super::*;

#[test]
fn find_duty_of_roles() {
    let list_duties =
        |rule: YesRule| [MemberRole::Owner, MemberRole::Editor].map(|role| rule.has_duty(role));
    assert_eq!(list_duties(YesRule::Nobody), [false, false]);
    assert_eq!(list_duties(YesRule::Team), [false, true]);
    assert_eq!(list_duties(YesRule::Guest), [true, true]);
}

#[test]
fn find_rule_of_guests() {
    assert_eq!(YesRule::find_first(true), YesRule::Team);
    assert_eq!(YesRule::find_first(false), YesRule::Guest);
    assert_eq!(YesRule::Guest.find_last(true), YesRule::Team);
    assert_eq!(YesRule::Guest.find_last(false), YesRule::Nobody);
    assert_eq!(YesRule::Team.find_last(false), YesRule::Team);
}
