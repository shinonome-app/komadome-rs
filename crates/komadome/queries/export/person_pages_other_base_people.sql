SELECT bp.person_id, bp.original_person_id,
       CONCAT(COALESCE(p.last_name, ''), ' ', COALESCE(p.first_name, '')) AS "name!"
FROM base_people bp
JOIN people p ON p.id = bp.original_person_id
WHERE bp.person_id = ANY($1)
ORDER BY bp.person_id, bp.original_person_id
