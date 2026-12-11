#!/usr/bin/env bash
#
# shinonome の db/schema.rb から、Postgres のスキーマ (SQL) を作る。
#
#   scripts/dump-schema.sh <shinonome のチェックアウト> [出力先 (既定: db/schema.sql)]
#
# komadome-rs は shinonome の DB を直接読む。そのスキーマの持ち主は shinonome なので、
# 出力 (db/schema.sql) は shinonome の schema.rb から作った写しである。
# 使い捨ての DB を作って schema.rb を読み込み、pg_dump で取り出し、DB は消す。
# 手元の開発用 DB にも test 用 DB にも触れない。
#
# 要るもの: Rails が動く shinonome のチェックアウト、createdb / dropdb / pg_dump。
# 接続は libpq の環境変数 (PGHOST, PGUSER, PGPASSWORD ...) で決まる。
#   BASE_URL: 使い捨ての DB を指す URL の、DB 名より前の部分 (既定: postgres://localhost)
#
# pg_dump の major 版が、出力の形を決める。CI の Postgres と同じ 17 を使う。
set -euo pipefail

shinonome="${1:?usage: $0 <shinonome checkout> [output]}"
out="${2:-db/schema.sql}"
base_url="${BASE_URL:-postgres://localhost}"
db="komadome_schema_$$"

createdb "$db"
trap 'dropdb --if-exists "$db"' EXIT

# DATABASE_URL を渡すと Rails は test 用 DB を触らない。SKIP_TEST_DATABASE は念のため。
(
  cd "$shinonome"
  DATABASE_URL="$base_url/$db" SKIP_TEST_DATABASE=true RAILS_ENV=development \
    bin/rails db:schema:load >/dev/null
)

{
  echo "-- shinonome の db/schema.rb から scripts/dump-schema.sh で作った。手で編集しない。"
  # 差分が環境で変わらないよう、次の行を除く。
  #   \restrict / \unrestrict : pg_dump が毎回違う乱数を付ける。
  #   -- Dumped from / by ... : サーバーと pg_dump の版 (17.11 と 17.12 など) が入る。
  pg_dump --schema-only --no-owner --no-privileges --no-comments "$base_url/$db" \
    | grep -v -e '^\\\(un\)\{0,1\}restrict ' -e '^-- Dumped \(from\|by\) '
} >"$out"

echo "wrote $out ($(grep -c '^CREATE TABLE' "$out") tables)"
