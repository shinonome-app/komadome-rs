SELECT ob.work_id AS "work_id!", ob.title, ob.publisher, ob.first_pubdate,
       ob.input_edition, ob.proof_edition,
       bt.name AS "booktype_name?", ob.booktype_id
FROM original_books ob
LEFT JOIN booktypes bt ON bt.id = ob.booktype_id
WHERE ob.work_id = ANY($1)
ORDER BY ob.work_id, ob.id
