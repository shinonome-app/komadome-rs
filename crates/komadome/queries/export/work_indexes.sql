-- 公開中の作品を、かな列ごとの 作品一覧 ページ用に取り出す。
--
-- $1: 基準日。公開済み = work_status_id が 1 で、公開日がこの日以前。
-- $2: sortkey に当てる正規表現 (export/db_helpers.rs の sortkey_filter)。現行サイトと同じく、濁音、半濁音、
--     カタカナで始まる読みは清音のひらがなのページに載せ、先頭のかぎ括弧は読み飛ばす。
-- $3: true なら $2 に一致するもの (かな列)、false なら一致しないもの ("zz" 列 = かな以外)。
--     sortkey が NULL の作品は、どちらでも対象外 (NULL との比較は偽でも真でもない)。
-- 並びは、現行サイトと同じ、読みの順: sortkey、作品名読み、副題読み (副題読みのないものが先)。最後は id で決める。
-- 名前は 1 行に 1 人 (改行でつなぐ。ページは 1 人ずつ行を分けて出す)。
-- 欄につなぐ名前は、現行サイトと同じ、人物 ID の順: 著者名は著者 (role 1)、著者基本名は著者ごとの基本人物
-- (base_people。ない著者は飛ばす)、翻訳者名等は著者以外の全員 (翻訳者、校訂者、編者など)。
--
-- 列名の末尾の "!" は NULL にならない、"?" は NULL になりうる、の印 (docs/sql.md)。
-- 外部結合 (LEFT JOIN LATERAL) から来る列は、sqlx が NULL にならないと誤推定するので "?" で明示する。
-- 文字列の並びは、DB のロケールによらず、文字コードの順 (COLLATE "C")。本番の DB は LOCALE 'C' で、現行サイトと
-- 合うことを確かめたのもこの順 (docs/sql.md)。
SELECT w.id AS "id!",
       w.title AS "title!",
       w.title_kana AS "title_kana?",
       w.subtitle AS "subtitle?",
       CONCAT(COALESCE(p.last_name, ''), ' ', COALESCE(p.first_name, '')) AS "author_name!",
       p.id AS "person_id?",
       p.id AS "card_person_id?",
       kt.name AS "kana_type?",
       (SELECT string_agg(CONCAT(COALESCE(pe2.last_name, ''), ' ', COALESCE(pe2.first_name, '')), E'\n' ORDER BY wp2.person_id, wp2.id)
        FROM work_people wp2
        JOIN people pe2 ON pe2.id = wp2.person_id
        WHERE wp2.work_id = w.id AND wp2.role_id = 1) AS "author_text?",
       COALESCE((SELECT string_agg(base.name, E'\n' ORDER BY wp3.person_id, wp3.id)
        FROM work_people wp3
        JOIN LATERAL (
            SELECT CONCAT(COALESCE(op.last_name, ''), ' ', COALESCE(op.first_name, '')) AS name
            FROM base_people bp
            JOIN people op ON op.id = bp.original_person_id
            WHERE bp.person_id = wp3.person_id
            ORDER BY bp.original_person_id
            LIMIT 1
        ) base ON true
        WHERE wp3.work_id = w.id AND wp3.role_id = 1), '') AS "base_author_text!",
       COALESCE((SELECT string_agg(CONCAT(COALESCE(pe4.last_name, ''), ' ', COALESCE(pe4.first_name, '')), E'\n' ORDER BY wp4.person_id, wp4.id)
        FROM work_people wp4
        JOIN people pe4 ON pe4.id = wp4.person_id
        WHERE wp4.work_id = w.id AND wp4.role_id <> 1), '') AS "translator_text!"
FROM works w
LEFT JOIN LATERAL (
    SELECT pe.id, pe.last_name, pe.first_name
    FROM work_people wp2
    JOIN people pe ON pe.id = wp2.person_id
    WHERE wp2.work_id = w.id AND wp2.role_id = 1
    ORDER BY wp2.person_id, wp2.id
    LIMIT 1
) p ON true
LEFT JOIN kana_types kt ON kt.id = w.kana_type_id
WHERE w.work_status_id = 1 AND w.started_on <= $1
  AND (w.sortkey ~ $2) = $3
ORDER BY w.sortkey COLLATE "C", w.title_kana COLLATE "C", w.subtitle_kana COLLATE "C" NULLS FIRST, w.id
