# SQL (export)

`komadome export` が DB から読む SQL は、`crates/komadome/queries/export/*.sql` に置く。
`sqlx::query_file_as!` で読むので、カラム名の誤り、型の不一致、構造体とのずれは、**コンパイル時**に分かる。
SQL は、プレースホルダ (`$1` ...) だけで書く。`format!` で SQL を組み立てない（マクロは文字列リテラルしか受けない）。

## NULL の印

sqlx は、カラムが NULL になるかを、DB に問い合わせて**推定**する。この推定は当てにならない。
式 (`COALESCE`、`CONCAT`、`COUNT`) の結果は NULL かもしれないと見なされるうえ、`LEFT JOIN LATERAL` や
外部結合から来る列を、NULL にならないと**誤って**推定することがある。その列が実際に NULL を返すと、
実行時に `unexpected null; try decoding as an Option` で落ちる (開発データに、その行がなければ気付けない)。

そこで、推定に頼らず、列名の別名で明示する:

- `AS "title!"` : NULL にならない。Rust 側が `String` などの列。
- `AS "title_kana?"` : NULL になりうる。Rust 側が `Option` の列は、**すべて** `?` を付ける。

外部結合 (`LEFT JOIN`、`LEFT JOIN LATERAL`) から来る列は、とくに `?` を付け忘れないこと。
## ビルドと `.sqlx/`

マクロは、検査のために、ビルド時に DB を見るか、`.sqlx/` に保存したメタデータを読む。
CI と Docker は DB を持たないので、`SQLX_OFFLINE=true` で `.sqlx/` を読む。

SQL かスキーマを変えたら、メタデータを作り直してコミットする:

    cargo install sqlx-cli --version 0.9.1 --no-default-features --features postgres,rustls
    make sqlx-prepare

(`sqlx-cli` の版は、Cargo.lock の sqlx に合わせる。0.9 の sqlx-cli は `--locked` で入れられない。) 作り直さないと、オフラインのビルドは
`no cached data for this query` で失敗する。

`make sqlx-prepare` は、一時の DB を作り、db/schema.sql だけを入れて、`cargo sqlx prepare --workspace` を実行し、
DB を消す。サーバーは `SQLX_PG` (既定は `postgres://localhost`) で変えられる。

`make sqlx-check` (`cargo sqlx prepare --workspace --check`) は、`.sqlx/` が古いと失敗する。CI (ci.yml の sqlx ジョブ) は、
db/schema.sql を入れた Postgres 17 に対して、同じ検査を実行する。

**開発用の DB (`shinonome_development`) に対して作り直さないこと。** スキーマが同じでも、sqlx は外部結合や式の列の NULL を、
実行計画から推定する (上の「NULL の印」)。計画はデータの量で変わるので、データの入った DB では、空の DB と違う推定が
`.sqlx/` に書かれる。`?` と `!` の印があるので Rust の型は変わらないが、ファイルの中身が CI の作るものと食い違い、
CI の検査が落ちる。

## テスト (本物の Postgres で export を試す)

`commands/export/mod.rs` と `commands/generate_zip/mod.rs` のテストは、`#[sqlx::test]` で、テストごとに新しい
DB を作り、`db/schema.sql` と `crates/komadome/tests/db/data.sql` を入れて、すべての export と zip を実行する。
出力の各ファイルを `tests/golden/export/`、`tests/golden/zip/` の保存したものと比べ、NULL の経路 (著者のいない作品など) は、別に直接確かめる。

    DATABASE_URL=postgres://localhost/postgres cargo test export_      # DATABASE_URL は、DB を作れるサーバーを指す
    UPDATE_GOLDEN=1 DATABASE_URL=postgres://localhost/postgres cargo test export_   # 意図した変更のあと。差分を読む

`DATABASE_URL` がないと、これらのテストは失敗する (CI は Postgres を用意している)。
データは、少ない行で SQL の分かれ目を通すように書いてある (先頭のコメントを参照)。
SQL を変えたら、まず `?` と `!` の印と、このテストの出力の差を見る。

## 書き方

- 短いクエリ (数行まで) は、`sqlx::query_as!(Row, "SELECT ...")` のように、Rust の中に直接書く。
- 長いものは、`queries/` の `.sql` ファイルにして、`sqlx::query_file_as!` で読む。ファイルの先頭に、
  `$n` の意味と、規則 (公開済み、作業中) を、コメントで書く。
- 値を 1 つ返すものは `query_scalar!` / `query_file_scalar!`、型を名づけない行は `query!` / `query_file!`。
- 年の比較 (`extract(year FROM ...)`) は、結果が NUMERIC なので `::int` を付ける。付けないと、
  パラメータが NUMERIC と推定されて、コンパイルが通らない。
- `ORDER BY` は、行が一意に決まるように、最後に主キーなどを足す (同順位の行が、実行のたびに入れ替わり、
  出力が変わるのを防ぐ。`rsync` が、変わっていないファイルまで送ってしまう)。
- 列が `Option` でも、外部結合も式も通さず、テーブルの列をそのまま選ぶだけなら、`?` は要らない
  (sqlx は、テーブルの NOT NULL から、正しく推定できる)。それ以外は、上のとおり、明示する。

## 並び順

一覧の並びは、現行サイト (www.aozora.gr.jp を作っている旧システム) に合わせる。旧システムの規則のあとに、
行が一意に決まるように `id` を足してある。Rails 版 (komadome) は、同じ規則を `Work.in_reading_order`、
`Person.in_reading_order` と、図書カードのコンポーネントに持つ。変えるときは、両方を変える。

| 何の並びか | `ORDER BY` | SQL |
|---|---|---|
| 作品の一覧 | `sortkey, title_kana, subtitle_kana NULLS FIRST, id` | `work_indexes` `wip_work_indexes` `person_works` `list_inp_works` |
| 人物の一覧 | `sortkey, last_name_kana, sortkey2, first_name_kana, last_name, first_name, id` | `person_indexes` `person_all_indexes` `wip_person_indexes` |
| 図書カードの耕作員 | `worker_role_id, worker_id, id` | `cards_work_workers` |
| 図書カードの底本 | `booktype_id, id` (底本、底本の親本の順) | `cards_original_books` |
| CSV (作品と人物の一覧) | `people.sortkey, last_name_kana, sortkey2, first_name_kana, works.sortkey, subtitle_kana, works.id, work_people.id` (人物の読み、作品の読みの順。NULL は空文字列として先) | `generate_zip/basic` `generate_zip/finished_extended` |
| お知らせ (そらもよう、トップページのトピック) | `published_on DESC, id DESC` (同じ日は、あとから書いたものが先) | `news` `top_topics` `top_latest_news` |

- そらもようの年ごとのページを作るのは 2002 年から (`site_paths::SORAMOYOU_FIRST_GENERATED_YEAR`)。DB のお知らせは 2001 年の
  途中からしかなく、1997〜2001 年のページは、現行サイトが手で書いたまま置いている静的ファイル。作ると、中身のないページで
  それを上書きしてしまう。年へのリンクは 1997 年から出す。これらのページは、静的ファイルとして公開サーバーに置く。
- 底本と関連サイトの備考は、公開する `note` (`original_books.note`、`sites.note`) だけを読む。
  非公開の備考 (`original_book_secrets.memo`、`site_secrets.memo`) は読まない。空白だけの備考は、行を出さない。
  ただし作家ページの関連サイトは、現行サイトと同じく、備考がなくても「備考：」の行を出す。
- 一覧をかなのページ (か、き、… と「その他」) に分ける規則は、現行サイトのもの (旧システムの `getKanaQuery`)。
  読み (`sortkey`) が濁音、半濁音、カタカナで始まるものは、清音のひらがなのページに載せる (「ぱんとまいむ」は「は」)。
  先頭のかぎ括弧 (`“「『`) は読み飛ばす。どのかなでも始まらないものが「その他」。規則は `generator/kana.rs` の 1 か所にあり、
  SQL には正規表現として渡す (`export/db_helpers.rs` の `sortkey_filter`)。
- 文字列で並べる列には `COLLATE "C"` を付け、DB のロケールによらず文字コードの順にする。本番の DB は `LOCALE 'C'` で
  作られていて、現行サイトと並びが合うことを確かめたのもこの順。付けないと、ロケールの違う DB (CI の Postgres、
  `db:create` で作った DB) では、濁音、カタカナ、記号で始まる読みの位置が変わる。
- `subtitle_kana` は、副題のない作品で NULL のものと空文字列のものがある。どちらも、副題のある作品より先に並べる
  (`NULLS FIRST`)。
- 図書カードに載せる人物は、役割ごとに人物 ID の順 (`cards_work_people`)。先頭の著者が「最初の著者」(次の節) になる。
- 一覧の 1 つの欄につなぐ名前も、現行サイトと同じ順: 人物 (著者名、著者基本名、翻訳者名等) は人物 ID の順、
  耕作員 (入力者、校正者) は耕作員 ID の順。CSV (`generate_zip`) も同じ。Rails 版は `Work#author_text` などが持つ。
- 「翻訳者名等」の欄は、翻訳者だけでなく、著者以外の全員 (校訂者、編者など) を載せる。作業中の一覧では、
  名前に人物 ID を添える (`田山 花袋(214)`)。「著者基本名」は、著者ごとの基本人物 (`base_people`)。
- 作家リストの件数は、人物と作品の組 (`work_people` の行) を数える。著者と翻訳者を兼ねる作品は 2 件になる。
  作家ページがその作品を 2 行載せるのと合う。人物 0 (著者なし) は、作家リストに載せない。
- 現行サイトと同じにならない所が 2 つある。読みも副題読みも同じ作品 (同名の作品) は、旧システムでは順が決まって
  いない。また、旧システムの DB は EUC-JP のバイト順で比べるので、全角の記号や数字、長音、漢字が順を決める所は、
  UTF-8 の順と食い違う。

## 「著者」の定義 (図書カードの URL)

図書カードの URL は `/cards/<最初の著者>/card<作品>.html` で、「最初の著者」は、
`work_people` の `role_id = 1` のうち、人物 ID (`person_id`) が最小の人物。現行サイトと同じ決め方で、
作品のファイル (`/cards/<最初の著者>/files/`) の置き場所も、これで決まる。
図書カードは、作品ごとに 1 枚で、最初の著者の下にだけ置く (共著者や翻訳者の下には置かない)。

この定義は、次の所に書いてある。変えるときは、すべてを一緒に変える。Rails 版は `Work#first_author`。

- `export/works_without_author.sql` (著者のいない公開作品で export を止める検査)
- `export/work_indexes.sql`、`export/wip_work_indexes.sql` (`LEFT JOIN LATERAL` の `ORDER BY wp2.person_id`)
- `export/person_works.sql`
- `export/whatsnew_card_people.sql`
- `export/cards_work_people.sql` (役割、人物 ID の順。先頭の著者を `export/cards.rs` が使う)
- `export/top_authors.sql` (人物 ID の順に返し、`export/top.rs` が最小を選ぶ)
- `generate_zip/finished_extended.sql` (CSV に書く図書カードとファイルの URL)

検査だけが先に変わると、検査は通るのにビルドで落ちる。`export/mod.rs` のテスト
`the_author_check_agrees_with_the_pages_data` が、検査と `work_indexes` の食い違いを検出する。

## 移行の状況

`export` と `generate_zip` の SQL は、すべて、コンパイル時に検査される形になった (`sqlx::query_as` などに、
実行時の文字列を渡している所は、残っていない)。

「公開済み」「作業中」の規則 (`work_status_id` の述語) は、各 SQL に直接書いてある。
公開済みは、ステータスが 1 (公開) で、公開日が基準日以前。作業中は、ステータスが 3〜15、または 1 で公開日が基準日より後。
12 (入力取り消し) は、現行サイトが作業中の一覧と CSV に載せているので、作業中に含める。13 (校了(点検前))、14 (校正受領)、
15 (公開保留) は、旧システムにないステータスで、これも作業中に含める。2 (非公開) は、どこにも出さない。
Rails 版は `Work.published` と `Work.unpublished` に同じ規則を持つ。変えるときは両方を変える。
`export/db_helpers.rs` のテストが、決まった形 (作品の表の別名 `w` を含む) のどれかであることを確かめる。
