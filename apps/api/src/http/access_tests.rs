use super::*;

fn build_member(role: MemberRole) -> WorkspaceMember {
    WorkspaceMember {
        workspace_id: Uuid::nil(),
        catalog_id: None,
        is_confirmed: true,
        person_id: None,
        can_remind: false,
        has_plan: true,
        role,
        guest_email: None,
    }
}

#[test]
fn reject_payment_of_editor() {
    assert!(build_member(MemberRole::Owner).validate_owner().is_ok());
    let refused = build_member(MemberRole::Editor).validate_owner();
    assert!(matches!(refused, Err(DomainError::Forbidden(_))));
}
