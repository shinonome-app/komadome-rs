-- 図書カードの底本。底本、底本の親本の順 (現行サイトと同じ)。
-- note は公開する備考。非公開の備考 (original_book_secrets.memo) は読まない。
-- $1: 作品 ID の配列。
SELECT ob.work_id AS "work_id!", ob.title, ob.publisher, ob.first_pubdate,
       ob.input_edition, ob.proof_edition, ob.note,
       bt.name AS "booktype_name?", ob.booktype_id
FROM original_books ob
LEFT JOIN booktypes bt ON bt.id = ob.booktype_id
WHERE ob.work_id = ANY($1)
ORDER BY ob.work_id, ob.booktype_id, ob.id
