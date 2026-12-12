SELECT work_id, name, num, note
FROM bibclasses
WHERE work_id = ANY($1)
ORDER BY work_id, id
