\set ON_ERROR_STOP on
\pset format unaligned
\pset tuples_only on
SET TIME ZONE 'UTC';
BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY;

\o workspaces.jsonl
WITH draft AS (
  SELECT c.workspace_id, c.archived_at, c.created_at, c.id AS content_id, v.position,
    jsonb_build_object(
      'id', v.id,
      'kind', v.format,
      'title', c.title,
      'text', v.body,
      'slides', v.slides,
      'files', (SELECT coalesce(jsonb_agg(f.key ORDER BY f.place), '[]')
        FROM jsonb_array_elements_text(v.images) WITH ORDINALITY f(key, place)
        WHERE f.key ~* '\.(png|jpe?g|webp|mp4)$'),
      'posts', (SELECT coalesce(jsonb_agg(jsonb_build_object(
          'channel', p.channel,
          'is_out', p.status = 'published',
          'at', CASE p.status WHEN 'published' THEN coalesce(p.published_at, p.scheduled_for)
            ELSE p.scheduled_for END,
          'planned_by', p.created_by
        ) ORDER BY p.scheduled_for, p.id), '[]')
        FROM publication p WHERE p.variant_id = v.id
          AND p.status IN ('scheduled', 'publishing', 'published')),
      'is_ai_made', c.ai_media,
      'created_at', c.created_at
    ) AS body
  FROM content c JOIN content_variant v ON v.content_id = c.id
  WHERE btrim(v.body) <> '' OR jsonb_array_length(v.slides) > 0
), work AS (
  SELECT workspace_id,
    jsonb_agg(body ORDER BY created_at, content_id, position)
      FILTER (WHERE archived_at IS NULL) AS drafts,
    jsonb_agg(body ORDER BY created_at, content_id, position)
      FILTER (WHERE archived_at IS NOT NULL) AS archive
  FROM draft GROUP BY workspace_id
)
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
    SELECT jsonb_strip_nulls(jsonb_build_object(
      'name', v.content #>> '{profile,name}',
      'website', v.content #>> '{profile,url}',
      'about', v.content #>> '{profile,description}',
      'products', jsonb_path_query_array(v.content, '$.profile.products[*].name'),
      'buyers', jsonb_path_query_array(v.content, '$.audience.personas[*].name'),
      'language', v.content #>> '{profile,language}',
      'tone', v.content #>> '{voice,tone,preset}',
      'colors', v.content #> '{assets,colors}',
      'topics', jsonb_path_query_array(v.content, '$.audience.topics[*].label'),
      'left_out', coalesce(v.content #> '{voice,bannedPhrases}', '[]')
        || coalesce(v.content #> '{voice,sensitiveTopics}', '[]')
        || coalesce(v.content #> '{audience,excludedKeywords}', '[]'),
      'regions', coalesce(v.content #> '{audience,regions}',
        jsonb_path_query_array(v.content, '$.audience.personas[*].regions[*]')),
      'rivals', jsonb_path_query_array(v.content, '$.audience.competitors[*].name'),
      'logo', v.content #>> '{assets,logo,storageKey}'
    ))
    FROM brand b JOIN brand_version v ON v.brand_id = b.id AND v.version = b.current_version
    WHERE b.workspace_id = w.id
  ),
  'credits', (
    SELECT jsonb_build_object(
      'id', p.id,
      'plan', p.plan,
      'starts_at', p.starts_at,
      'ends_at', p.ends_at,
      'granted', p.granted,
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
  'drafts', coalesce(k.drafts, '[]'),
  'archive', coalesce(k.archive, '[]'),
  'waiting', jsonb_build_object(
    'empty_drafts', (SELECT count(*) FROM content c WHERE c.workspace_id = w.id
      AND c.archived_at IS NULL AND NOT EXISTS (SELECT 1 FROM content_variant v WHERE v.content_id = c.id
        AND (btrim(v.body) <> '' OR jsonb_array_length(v.slides) > 0))),
    'archived_drafts', (SELECT count(*) FROM content c
      WHERE c.workspace_id = w.id AND c.archived_at IS NOT NULL),
    'own_channels', (SELECT count(*) FROM channel c
      WHERE c.workspace_id = w.id AND c.status IN ('connected', 'needs_reconnect')
      AND c.kind NOT IN ('x', 'linkedin')),
    'channels', (SELECT count(*) FROM channel c
      WHERE c.workspace_id = w.id AND c.status = 'connected')
  ) || (
    SELECT jsonb_build_object('undated_drafts', count(DISTINCT v.id), 'undated_draft', min(v.id::text))
    FROM publication p
      JOIN content c ON c.id = p.content_id AND c.archived_at IS NULL
      JOIN content_variant v ON v.id = p.variant_id
        AND (btrim(v.body) <> '' OR jsonb_array_length(v.slides) > 0)
    WHERE p.workspace_id = w.id AND p.status = 'held'
      AND NOT EXISTS (SELECT 1 FROM publication o WHERE o.variant_id = p.variant_id
        AND o.status IN ('scheduled', 'publishing'))
  )
)
FROM workspace w LEFT JOIN work k ON k.workspace_id = w.id
WHERE w.deleted_at IS NULL ORDER BY w.created_at, w.id;

\o files.txt
SELECT DISTINCT f.key FROM content_variant v
  JOIN workspace w ON w.id = v.workspace_id AND w.deleted_at IS NULL,
  jsonb_array_elements_text(v.images) f(key)
WHERE f.key ~* '\.(png|jpe?g|webp|mp4)$'
UNION
SELECT v.content #>> '{assets,logo,storageKey}' FROM brand b
  JOIN workspace w ON w.id = b.workspace_id AND w.deleted_at IS NULL
  JOIN brand_version v ON v.brand_id = b.id AND v.version = b.current_version
WHERE v.content #>> '{assets,logo,storageKey}' IS NOT NULL;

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
