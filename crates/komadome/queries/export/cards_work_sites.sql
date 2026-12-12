SELECT ws.work_id, s.name AS site_name, s.url AS site_url
FROM work_sites ws
JOIN sites s ON s.id = ws.site_id
WHERE ws.work_id = ANY($1)
ORDER BY ws.work_id, ws.id
