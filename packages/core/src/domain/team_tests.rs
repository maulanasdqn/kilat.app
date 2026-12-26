use super::*;

fn build_person(id: Uuid, role: MemberRole) -> TeamPerson {
    TeamPerson {
        id,
        email: format!("{id}@example.com"),
        role,
    }
}

#[test]
fn show_person_one_time() {
    let (first, second) = (Uuid::new_v4(), Uuid::new_v4());
    let people = list_each_once(vec![
        build_person(second, MemberRole::Editor),
        build_person(first, MemberRole::Editor),
        build_person(second, MemberRole::Editor),
        build_person(first, MemberRole::Owner),
    ]);
    let ids: Vec<Uuid> = people.iter().map(|person| person.id).collect();
    assert_eq!(ids, [first, second]);
    assert_eq!(people[0].role, MemberRole::Owner);
}
