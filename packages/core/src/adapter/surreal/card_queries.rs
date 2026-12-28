pub const CREATE_CARD: &str = "RETURN {
    LET $row = type::record('projects', <uuid>$project_id);
    LET $known = (SELECT VALUE statuses.id FROM ONLY $row) ?? [];
    LET $places = (SELECT VALUE place FROM project_cards WHERE project_id = $project_id
        AND status_id = $status_id ORDER BY place LIMIT 1);
    LET $count = (SELECT count() FROM project_cards WHERE project_id = $project_id GROUP ALL)[0];
    LET $main = IF $main_id { type::record('project_cards', <uuid>$main_id) };
    IF $main AND (SELECT VALUE project_id FROM ONLY $main) != $project_id { RETURN []; };
    IF $status_id NOT IN $known OR ($count.count ?? 0) >= $max { RETURN []; };
    LET $number = (UPDATE ONLY $row SET last_number += 1 RETURN VALUE last_number);
    LET $card = type::record('project_cards', <uuid>$id);
    CREATE $card CONTENT $fields RETURN NONE;
    UPDATE $card SET project_id = $project_id, status_id = $status_id, number = $number,
        main_id = $main_id,
        place = ($places[0] ?? 0) - 1, moved_at = time::now(), created_at = time::now() RETURN NONE;
    RETURN (SELECT *, record::id(id) AS id FROM $card);
}";
pub const SAVE_CARD: &str = "UPDATE type::record('project_cards', <uuid>$id) MERGE $fields \
    WHERE project_id RETURN NONE";
pub const DELETE_CARD: &str = "RETURN {
    LET $lost = (SELECT VALUE <string>record::id(id) FROM project_cards
        WHERE project_id = $project_id AND (id = type::record('project_cards', <uuid>$id)
            OR main_id = $id));
    DELETE project_cards WHERE project_id = $project_id
        AND <string>record::id(id) IN $lost RETURN NONE;
    DELETE card_events, card_news WHERE card_id IN $lost RETURN NONE;
    DELETE card_emails WHERE card_id IN $lost AND !sent_at RETURN NONE;
    UPDATE card_emails SET subject = '', text = '', reasons = [], own_words = NONE,
        site_text = NONE, website = NONE, last = NONE
        WHERE card_id IN $lost RETURN NONE;
}";
pub const MOVE_CARD: &str = "RETURN {
    LET $card = type::record('project_cards', <uuid>$id);
    LET $row = type::record('projects', <uuid>$project_id);
    LET $known = (SELECT VALUE statuses.id FROM ONLY $row) ?? [];
    LET $old = (SELECT project_id, status_id FROM ONLY $card);
    IF $status_id NOT IN $known OR $old.project_id != $project_id { RETURN 0; };
    UPDATE $row SET turns = (turns ?? 0) + 1 RETURN NONE;
    LET $rest = (SELECT id, place FROM project_cards WHERE project_id = $project_id
        AND status_id = $status_id AND id != $card ORDER BY place).map(|$one| $one.id);
    LET $place = math::min([$place, array::len($rest)]);
    LET $rows = array::concat(array::slice($rest, 0, $place), [$card], array::slice($rest, $place));
    IF $old.status_id != $status_id {
        UPDATE $card SET status_id = $status_id, old_status_id = $old.status_id, moved_at = time::now() RETURN NONE;
    };
    FOR $i IN 0..array::len($rows) { UPDATE $rows[$i] SET place = $i WHERE place != $i RETURN NONE; };
    RETURN 1;
}";
