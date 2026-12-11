SELECT ww.work_id,
       w.name AS "worker_name?",
       wr.name AS "worker_role_name?"
FROM work_workers ww
LEFT JOIN workers w ON w.id = ww.worker_id
LEFT JOIN worker_roles wr ON wr.id = ww.worker_role_id
WHERE ww.work_id = ANY($1)
ORDER BY ww.work_id, ww.id
