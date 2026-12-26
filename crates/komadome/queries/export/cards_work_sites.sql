-- 図書カードの関連サイト。
--
-- 現行サイトと同じく、作品の関連サイトに、作品の人物 (著者、翻訳者など、役割を問わない) の関連サイトを加える。
-- 同じサイトは 1 回だけ出す。並びは、作品の関連サイト (登録順 = work_sites.id) のあとに、
-- 人物の関連サイト (登録順 = person_sites.id)。Rails 版は Work#card_sites。
-- site_note は公開する備考 (sites.note)。非公開の備考 (site_secrets.memo) は読まない。
-- $1: 作品 ID の配列。
SELECT x.work_id AS "work_id!", s.name AS "site_name?", s.url AS "site_url?", s.note AS "site_note?"
FROM (
    -- 作品とサイトの組ごとに 1 行。作品の関連サイト (source 0) を、人物のもの (source 1) より優先して残す。
    SELECT DISTINCT ON (links.work_id, links.site_id)
           links.work_id, links.site_id, links.source, links.link_id
    FROM (
        SELECT ws.work_id, ws.site_id, 0 AS source, ws.id AS link_id
        FROM work_sites ws
        WHERE ws.work_id = ANY($1)
        UNION ALL
        SELECT wp.work_id, ps.site_id, 1 AS source, ps.id AS link_id
        FROM work_people wp
        JOIN person_sites ps ON ps.person_id = wp.person_id
        WHERE wp.work_id = ANY($1)
    ) links
    ORDER BY links.work_id, links.site_id, links.source, links.link_id
) x
JOIN sites s ON s.id = x.site_id
ORDER BY x.work_id, x.source, x.link_id, x.site_id
