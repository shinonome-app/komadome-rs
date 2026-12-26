SELECT ww.work_id, ww.worker_role_id,
       w.name AS "worker_name?"
FROM work_workers ww
LEFT JOIN workers w ON w.id = ww.worker_id
WHERE ww.work_id = ANY($1)
ORDER BY ww.work_id, ww.worker_role_id, ww.worker_id, ww.id
