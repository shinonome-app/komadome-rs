SELECT id, title, subtitle AS "subtitle?", started_on AS "started_on?"
FROM works
WHERE work_status_id = 1
  AND started_on IS NOT NULL
  AND extract(year FROM started_on)::int = $1
  AND started_on <= $2
ORDER BY started_on DESC, id ASC
