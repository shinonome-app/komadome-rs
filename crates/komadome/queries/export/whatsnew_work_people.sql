SELECT wp.work_id, wp.role_id,
       CONCAT(COALESCE(p.last_name, ''), ' ', COALESCE(p.first_name, '')) AS "person_name!"
FROM work_people wp
JOIN people p ON p.id = wp.person_id
WHERE wp.work_id = ANY($1)
ORDER BY wp.work_id, wp.role_id, wp.person_id
