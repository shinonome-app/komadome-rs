-- shinonome の管理画面で編集した、トップページの断片 (公開中の最新の 1 件)。
-- shinonome の EditableContent.latest_published_for と、並び順を合わせる。
SELECT value AS "value?" FROM editable_contents
WHERE area_name = 'top' AND "key" = 'main' AND status = 'published'
ORDER BY published_at DESC, created_at DESC
LIMIT 1
