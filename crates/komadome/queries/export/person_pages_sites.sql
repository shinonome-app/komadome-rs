SELECT ps.person_id, s.name AS "site_name?", s.url AS "site_url?", s.note AS "site_note?"
FROM person_sites ps
JOIN sites s ON s.id = ps.site_id
WHERE ps.person_id = ANY($1)
ORDER BY ps.person_id, ps.id
