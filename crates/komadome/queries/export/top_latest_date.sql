-- 指定年に公開された作品の、最新の公開日 (なければ NULL)。
-- $1: 基準日。$2: 年。
SELECT MAX(started_on) AS "started_on?"
FROM works
WHERE work_status_id = 1
  AND started_on IS NOT NULL
  AND started_on <= $1
  AND extract(year FROM started_on)::int = $2
