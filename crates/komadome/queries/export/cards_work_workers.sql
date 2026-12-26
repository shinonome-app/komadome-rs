-- 図書カードの耕作員。役割 (入力者、校正者) ごとに、耕作員 ID の順 (現行サイトと同じ)。
-- $1: 作品 ID の配列。
SELECT ww.work_id,
       w.name AS "worker_name?",
       wr.name AS "worker_role_name?"
FROM work_workers ww
LEFT JOIN workers w ON w.id = ww.worker_id
LEFT JOIN worker_roles wr ON wr.id = ww.worker_role_id
WHERE ww.work_id = ANY($1)
ORDER BY ww.work_id, ww.worker_role_id, ww.worker_id, ww.id
