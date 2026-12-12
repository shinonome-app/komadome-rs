-- 公開済みで、著者 (role 1) のいない作品。
--
-- 図書カードの URL (`/cards/<最初の著者>/card<作品>.html`) は、最初の著者の ID で作る。
-- 著者がいない公開済みの作品は、URL を作れない (docs/sql.md)。
-- $1: 基準日。公開済み = work_status_id が 1 で、公開日がこの日以前。
SELECT w.id AS "id!", w.title AS "title!"
FROM works w
WHERE w.work_status_id = 1 AND w.started_on <= $1
  AND NOT EXISTS (
      SELECT 1 FROM work_people wp WHERE wp.work_id = w.id AND wp.role_id = 1
  )
ORDER BY w.id
