\set ON_ERROR_STOP on
\pset format unaligned
\pset tuples_only on
SET TIME ZONE 'UTC';
BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY;

\o workspaces.jsonl
SELECT jsonb_build_object(
  'id', w.id,
  'time_zone', w.timezone,
  'created_at', w.created_at,
  'people', (
    SELECT coalesce(jsonb_agg(jsonb_build_object(
      'id', u.id,
      'email', u.email,
      'password_hash', (SELECT a.password FROM account a
        WHERE a.user_id = u.id AND a.provider_id = 'credential' LIMIT 1),
      'is_confirmed', u.email_verified,
      'is_closed', u.deactivated_at IS NOT NULL,
      'has_second_step', coalesce(u.two_factor_enabled, false),
      'role', CASE m.role WHEN 'owner' THEN 'owner' ELSE 'editor' END,
      'created_at', u.created_at
    ) ORDER BY m.role = 'owner' DESC, m.created_at, m.id), '[]')
    FROM workspace_member m JOIN "user" u ON u.id = m.user_id
    WHERE m.workspace_id = w.id
  ),
  'brand', (
    SELECT jsonb_build_object(
      'name', v.content #>> '{profile,name}',
      'website', v.content #>> '{profile,url}',
      'about', v.content #>> '{profile,description}',
      'products', jsonb_path_query_array(v.content, '$.profile.products[*].name'),
      'buyers', jsonb_path_query_array(v.content, '$.audience.personas[*].name'),
      'language', v.content #>> '{profile,language}',
      'tone', v.content #>> '{voice,tone,preset}',
      'colors', v.content #> '{assets,colors}',
      'topics', jsonb_path_query_array(v.content, '$.audience.topics[*].label'),
      'regions', coalesce(v.content #> '{audience,regions}',
        jsonb_path_query_array(v.content, '$.audience.personas[*].regions[*]')),
      'rivals', jsonb_path_query_array(v.content, '$.audience.competitors[*].name')
    )
    FROM brand b JOIN brand_version v ON v.brand_id = b.id AND v.version = b.current_version
    WHERE b.workspace_id = w.id
  ),
  'credits', (
    SELECT jsonb_build_object(
      'id', p.id,
      'plan', p.plan,
      'starts_at', p.starts_at,
      'ends_at', p.ends_at,
      'left', p.granted + (SELECT coalesce(sum(l.amount), 0) FROM credit_ledger l
        WHERE l.period_id = p.id AND l.kind = 'consume')
    )
    FROM credit_period p WHERE p.workspace_id = w.id
    ORDER BY p.starts_at DESC LIMIT 1
  ),
  'subscription', (
    SELECT jsonb_build_object(
      'created_at', s.created_at,
      'customer_id', s.customer_id,
      'subscription_id', s.subscription_id,
      'item_id', s.item_id,
      'plan', s.plan,
      'status', CASE s.status WHEN 'cancelled' THEN 'ended' ELSE s.status END,
      'starts_at', s.period_start,
      'ends_at', s.period_end,
      'is_ending', s.cancel_at_period_end,
      'workspace_id', s.workspace_id
    )
    FROM workspace_subscription s WHERE s.workspace_id = w.id AND s.plan IS NOT NULL
  ),
  'open_until', (SELECT s.access_until FROM workspace_subscription s WHERE s.workspace_id = w.id),
  'waiting', jsonb_build_object(
    'drafts', (SELECT count(*) FROM content c WHERE c.workspace_id = w.id),
    'planned_posts', (SELECT count(*) FROM publication p
      WHERE p.workspace_id = w.id AND p.status IN ('scheduled', 'held')),
    'own_channels', (SELECT count(*) FROM channel c
      WHERE c.workspace_id = w.id AND c.status IN ('connected', 'needs_reconnect')
      AND c.kind NOT IN ('x', 'linkedin')),
    'channels', (SELECT count(*) FROM channel c
      WHERE c.workspace_id = w.id AND c.status = 'connected')
  )
)
FROM workspace w WHERE w.deleted_at IS NULL ORDER BY w.created_at, w.id;

\o numbers.json
SELECT jsonb_build_object(
  'workspaces', (SELECT count(*) FROM workspace WHERE deleted_at IS NULL),
  'closed_workspaces', (SELECT count(*) FROM workspace WHERE deleted_at IS NOT NULL),
  'people', (SELECT count(*) FROM "user" WHERE deactivated_at IS NULL),
  'closed_people', (SELECT count(*) FROM "user" WHERE deactivated_at IS NOT NULL),
  'people_alone', (SELECT count(*) FROM "user" u WHERE deactivated_at IS NULL
    AND NOT EXISTS (SELECT 1 FROM workspace_member m JOIN workspace w ON w.id = m.workspace_id
      WHERE m.user_id = u.id AND w.deleted_at IS NULL)),
  'odd_plans', (SELECT count(*) FROM workspace_subscription WHERE plan IS NULL)
);
\o
COMMIT;
