-- export のテスト用のデータ (db/schema.sql のあとに流し込む)。基準日は 2026-06-15。
--
-- 少ない行で、SQL の分かれ目を通す。とくに、NULL になりうる列と、公開の境界:
--   著者のいない公開作品 (2)、著者のいない作業中の作品 (6)、定本のない作業中の作品 (6)、
--   sortkey が NULL の作品 (9) と人物 (105)、かな以外で始まる sortkey (7, 人物 103)、
--   公開日が基準日より後の公開済みの作品 (4, 作業中として扱う)、非公開の作品 (8, どこにも出ない)、
--   公開日のないお知らせ (3) と、公開日が基準日より後のお知らせ (4)。どちらも、どこにも出ない。
--   2001 年のお知らせ (7) も出ない: そらもようのページを作るのは 2002 年から (それより前は静的ファイル)。
--
-- 並び順 (現行サイトと同じ規則。id の順、登録の順とは逆になるように入れてある):
--   作品は sortkey、作品名読み、副題読み (ないものが先)、id: 公開中の 12, 13, 11, 10 と、作業中の 15, 14。
--   人物は sortkey、姓読み、sortkey2、名読み、姓、名、id: 107 (伊東), 106 (伊藤)。
--   図書カードの耕作員は役割ごとに耕作員 ID の順、底本は親本より先、著者名は人物 ID の順 (作品 10, 11)。
--   一覧の 1 つの欄につなぐ名前も同じ: 人物は人物 ID の順、耕作員は耕作員 ID の順 (作品 10, 14)。
--   「翻訳者名等」は著者以外の全員。作品 2 の編者 (105) も載る。別名の人物は 107 (基本人物は 106)。
--   作品 11 は、最初に登録された著者 (104) と、人物 ID が最小の著者 (101) が違う。最初の著者は 101 で、
--   図書カードは 101 の下にだけ出る (docs/sql.md)。作品 1, 10 の翻訳者 (104, 107) の下にも出ない。
--
-- 備考: 作品 1 は本文と link.js のタグ、作品 10 は link.js のタグだけ (備考の欄は出る。中身は空)、
--   ほかの作品は備考なし (NULL。作品 12 は空文字列。どちらも備考の欄を出さない)。
--
-- 関連サイト: 図書カードには、作品のサイトと、作品の人物 (役割を問わない) のサイトを出す (cards_work_sites.sql)。
--   作品 1 は、自分のサイト 1 (著者 101 のサイトでもある。1 回だけ出す) と、翻訳者 104 のサイト 2。
--   作品 10 は、自分のサイトがなく、著者 101 のサイト 1 と、翻訳者 104 のサイト 2 (人物のサイトの登録順)。
--
-- 名前の登録されていないファイル (作品 10): 名前は、作品 ID と、ファイル種別、圧縮形式の拡張子から決まる
--   (generator/site_paths.rs の workfile_name)。10.ebk (圧縮なし) と 10_ruby.zip。
--
-- 規則 (docs/sql.md): 公開済み = work_status_id が 1 で started_on <= 基準日。
--                     作業中   = work_status_id が 3〜15、または 1 で started_on > 基準日。
--                     12 (入力取り消し) は、現行サイトが作業中の一覧に載せているので、作業中に含める (作品 16)。
--                     13 (校了(点検前))、14 (校正受領)、15 (公開保留) も作業中 (作品 17, 18, 19)。Rails の Work.unpublished と同じ。

-- schema.sql は pg_dump の先頭で search_path を空にする (接続に残る)。テストの SQL は
-- スキーマ名なしでテーブルを呼ぶので、戻す。
SET search_path TO public;

-- 出力に出ない時刻は固定する (各テーブルの created_at / updated_at の既定値)。
DO $$
DECLARE c record;
BEGIN
  FOR c IN SELECT table_name, column_name FROM information_schema.columns
           WHERE table_schema = 'public' AND column_name IN ('created_at', 'updated_at')
             AND is_nullable = 'NO' AND column_default IS NULL
  LOOP
    EXECUTE format('ALTER TABLE %I ALTER COLUMN %I SET DEFAULT TIMESTAMP ''2026-01-01''', c.table_name, c.column_name);
  END LOOP;
END $$;

INSERT INTO kana_types (id, name) VALUES (1, '新字新仮名'), (2, '旧字旧仮名');
INSERT INTO roles (id, name) VALUES (1, '著者'), (2, '翻訳者'), (3, '編者');
INSERT INTO work_statuses (id, name, sort_order) VALUES (1, '公開', 1), (2, '非公開', 2), (3, '入力中', 3), (4, '校正中', 4);
INSERT INTO booktypes (id, name) VALUES (1, '底本'), (2, '底本の親本');
INSERT INTO worker_roles (id, name) VALUES (1, '入力'), (2, '校正');
INSERT INTO charsets (id, name) VALUES (1, 'JIS X 0208');
INSERT INTO file_encodings (id, name) VALUES (1, 'ShiftJIS');
INSERT INTO compresstypes (id, name, extension) VALUES (1, 'zip', 'zip');
INSERT INTO filetypes (id, name, extension, is_html, is_text, is_rtxt) VALUES
  (1, 'テキストファイル(ルビあり)', 'txt', false, true, true),
  (2, 'XHTMLファイル', 'html', true, false, false);

INSERT INTO people (id, last_name, last_name_kana, last_name_en, first_name, first_name_kana, first_name_en,
                    born_on, died_on, copyright_flag, url, description, sortkey, sortkey2) VALUES
  (101, '太宰', 'だざい', 'Dazai', '治', 'おさむ', 'Osamu', '1909-06-19', '1948-06-13', true, 'https://example.com/dazai', '小説家', 'たさい', 'おさむ'),
  (102, '紫式部', 'むらさきしきぶ', NULL, NULL, NULL, NULL, NULL, NULL, false, NULL, NULL, 'むらさきしきぶ', NULL),
  (103, '100年太郎', 'ひゃくねんたろう', NULL, NULL, NULL, NULL, NULL, NULL, false, NULL, NULL, '100ねんたろう', NULL),
  (104, '森', 'もり', 'Mori', '鴎外', 'おうがい', 'Ogai', NULL, NULL, false, NULL, NULL, 'もり', 'おうがい'),
  (105, '無名', 'むめい', NULL, NULL, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, NULL),
  (106, '伊藤', 'いとう', NULL, '六郎', 'ろくろう', NULL, NULL, NULL, false, NULL, NULL, 'いとう', 'ろくろう'),
  (107, '伊東', 'いとう', NULL, '六郎', 'ろくろう', NULL, NULL, NULL, false, NULL, NULL, 'いとう', 'ろくろう');
INSERT INTO base_people (person_id, original_person_id) VALUES (107, 106);

INSERT INTO works (id, title, title_kana, subtitle, kana_type_id, work_status_id, started_on, user_id, sortkey, description, note) VALUES
  (1, 'ある朝', 'あるあさ', 'その一', 1, 1, '2026-01-01', 1, 'あるあさ', '説明' || E'\n' || '二行目', '注記<br><div id=link"></div><script type="text/javascript" src="../link.js"></script>'),
  (2, '作者不明の話', 'さくしゃふめいのはなし', NULL, 1, 1, '2026-02-01', 1, 'さくしゃふめいのはなし', NULL, NULL),
  (3, '源氏物語', NULL, NULL, 2, 1, '2026-03-01', 1, 'けんじものがたり', NULL, NULL),
  (4, '未来の作品', 'みらいのさくひん', NULL, 1, 1, '2027-01-01', 1, 'みらいのさくひん', NULL, NULL),
  (5, '入力中の作品', 'にゅうりょくちゅうのさくひん', NULL, 1, 3, '2026-05-01', 1, 'にゅうりょくちゅうのさくひん', NULL, NULL),
  (6, '著者なしの作業中', 'ちょしゃなしのさぎょうちゅう', NULL, 1, 4, '2026-05-02', 1, 'ちょしゃなしのさぎょうちゅう', NULL, NULL),
  (7, '100年の孤独', 'ひゃくねんのこどく', NULL, 1, 1, '2026-04-01', 1, '100ねんのこどく', NULL, NULL),
  (8, '非公開の作品', 'ひこうかいのさくひん', NULL, 1, 2, '2026-01-01', 1, 'ひこうかいのさくひん', NULL, NULL),
  (9, '並び順のない作品', NULL, NULL, 1, 1, '2026-05-15', 1, NULL, NULL, NULL);

-- 著者 (role 1)、翻訳者 (2)、編者 (3)。作品 2 と 6 には著者がいない。
INSERT INTO work_people (work_id, person_id, role_id) VALUES
  (1, 101, 1), (1, 104, 2),
  (2, 105, 3),
  (3, 102, 1),
  (4, 101, 1),
  (5, 101, 1), (5, 104, 2),
  (7, 103, 1),
  (8, 101, 1),
  (9, 102, 1);

-- note は公開する備考。底本にも親本にも出す。非公開の備考 (original_book_secrets.memo) は、ここには入れない。
INSERT INTO original_books (work_id, title, publisher, first_pubdate, input_edition, proof_edition, booktype_id, note) VALUES
  (1, '底本一', '出版社一', '1948', '初版', '再版', 1, '1970（昭和45）年6月15日25刷改版<br>' || E'\n' || '字下げあり'),
  (1, '親本一', NULL, NULL, NULL, NULL, 2, '底本は親本の覆刻版です。'),
  (5, '入力中の底本', '出版社二', '1950', '第二版', NULL, 1, NULL);

INSERT INTO workers (id, name, name_kana, sortkey) VALUES (1, '入力者一', 'にゅうりょくしゃいち', 'にゅうりょくしゃいち'), (2, '校正者一', 'こうせいしゃいち', 'こうせいしゃいち');
INSERT INTO work_workers (work_id, worker_id, worker_role_id) VALUES (1, 1, 1), (1, 2, 2), (5, 1, 1), (5, 2, 2);

INSERT INTO workfiles (work_id, filetype_id, compresstype_id, file_encoding_id, charset_id, filesize, filename, url, registered_on, last_updated_on) VALUES
  (1, 1, 1, 1, 1, 1234, '1_ab.zip', NULL, '2026-01-01', '2026-01-02'),
  (1, 2, 1, 1, 1, 5678, 'a.html', NULL, '2026-01-01', NULL);

INSERT INTO bibclasses (work_id, name, num, note) VALUES (1, 'NDC', '913', '小説'), (1, 'NDC', '914', NULL);
INSERT INTO sites (id, name, url, note) VALUES (1, '太宰ファンサイト', 'https://example.com/fan', '未公開の作品を参照できます。');
INSERT INTO person_sites (person_id, site_id) VALUES (101, 1);
INSERT INTO work_sites (work_id, site_id) VALUES (1, 1);

INSERT INTO news_entries (id, published_on, title, body, flag) VALUES
  (1, '2026-06-01', 'お知らせ一', '一行目' || E'\n' || '二行目', true),
  (2, '2026-05-01', 'お知らせ二', '本文', false),
  (3, NULL, '日付のないお知らせ', '本文', true),
  (4, '2026-06-16', '基準日より後のお知らせ', '本文', true),
  -- 同じ公開日のお知らせ (2, 5, 6) は、現行サイトと同じく id の大きい順: 6, 5, 2。トピック (flag) は 6, 5。
  (5, '2026-05-01', '同じ日のお知らせ', '本文', true),
  (6, '2026-05-01', '同じ日の、あとから書いたお知らせ', '本文', true),
  -- 2001 年以前のお知らせ。そらもようの 1997〜2001 年のページは静的ファイルなので、取り出さない。
  (7, '2001-11-01', '2001 年のお知らせ', '本文', false);
INSERT INTO editable_contents (area_name, key, value, status) VALUES ('top', 'main', '<p>編集された内容</p>', 'published');

-- 並び順を確かめる行 (先頭のコメントを参照)。
INSERT INTO works (id, title, title_kana, subtitle, subtitle_kana, kana_type_id, work_status_id, started_on, user_id, sortkey) VALUES
  (10, 'シリーズ', 'しりいず', '02 二話', '02 にわ', 1, 1, '2026-01-10', 1, 'しりいす'),
  (11, 'シリーズ', 'しりいず', '01 一話', '01 いちわ', 1, 1, '2026-01-11', 1, 'しりいす'),
  (12, 'しりいす', 'しりいす', NULL, NULL, 1, 1, '2026-01-12', 1, 'しりいす'),
  (13, 'シリーズ', 'しりいず', NULL, NULL, 1, 1, '2026-01-13', 1, 'しりいす'),
  (14, '連載', 'れんさい', '下', 'した', 1, 3, '2026-05-03', 1, 'れんさい'),
  (15, '連載', 'れんさい', '上', 'うえ', 1, 3, '2026-05-04', 1, 'れんさい');
INSERT INTO work_people (work_id, person_id, role_id) VALUES
  (10, 101, 1), (10, 107, 2), (10, 104, 2),
  (11, 104, 1), (11, 101, 1),
  (12, 101, 1),
  (13, 101, 1),
  (14, 101, 1), (14, 107, 2), (14, 104, 2),
  (15, 101, 1);
-- 備考が空白だけの底本 (底本十)。図書カードに備考の行を出さない。
INSERT INTO original_books (work_id, title, publisher, first_pubdate, input_edition, proof_edition, booktype_id, note) VALUES
  (10, '親本十', NULL, NULL, NULL, NULL, 2, NULL),
  (10, '底本十', '出版社十', '1960', '初版', NULL, 1, '　' || E'\n');
INSERT INTO workers (id, name, name_kana, sortkey) VALUES (3, '入力者二', 'にゅうりょくしゃに', 'にゅうりょくしゃに'), (4, '校正者二', 'こうせいしゃに', 'こうせいしゃに');
INSERT INTO work_workers (work_id, worker_id, worker_role_id) VALUES
  (10, 4, 2), (10, 2, 2), (10, 3, 1), (10, 1, 1),
  (14, 4, 2), (14, 2, 2), (14, 3, 1), (14, 1, 1);

-- 入力取り消し (12) の作品。作業中の一覧と、作業中の CSV に出る。
INSERT INTO work_statuses (id, name, sort_order) VALUES (12, '入力取り消し', 12);
INSERT INTO works (id, title, title_kana, subtitle, subtitle_kana, kana_type_id, work_status_id, started_on, user_id, sortkey) VALUES
  (16, '取り消した作品', 'とりけしたさくひん', NULL, NULL, 1, 12, '2026-05-05', 1, 'とりけしたさくひん');
INSERT INTO work_people (work_id, person_id, role_id) VALUES (16, 104, 1);

-- 校了(点検前) (13)、校正受領 (14)、公開保留 (15) の作品。どれも作業中の一覧と、作業中の CSV に出る。
INSERT INTO work_statuses (id, name, sort_order) VALUES (13, '校了（点検前）', 13), (14, '校正受領', 14), (15, '公開保留', 15);
INSERT INTO works (id, title, title_kana, subtitle, subtitle_kana, kana_type_id, work_status_id, started_on, user_id, sortkey) VALUES
  (17, '校了した作品', 'こうりょうしたさくひん', NULL, NULL, 1, 13, '2026-05-06', 1, 'こうりようしたさくひん'),
  (18, '受領した作品', 'じゅりょうしたさくひん', NULL, NULL, 1, 14, '2026-05-07', 1, 'しゆりようしたさくひん'),
  (19, '保留の作品', 'ほりゅうのさくひん', NULL, NULL, 1, 15, '2026-05-08', 1, 'ほりゆうのさくひん');
INSERT INTO work_people (work_id, person_id, role_id) VALUES (17, 104, 1), (18, 104, 1), (19, 104, 1);

-- 名前の登録されていないファイル。filename が NULL のものと、空文字列のもの。
INSERT INTO compresstypes (id, name, extension) VALUES (2, '圧縮なし', 'none');
INSERT INTO filetypes (id, name, extension, is_html, is_text, is_rtxt) VALUES
  (3, 'エキスパンドブックファイル', 'ebk', false, false, false),
  (4, 'テキストファイル(ルビあり、旧)', 'rtxt', false, true, true);
INSERT INTO workfiles (work_id, filetype_id, compresstype_id, file_encoding_id, charset_id, filesize, filename, url, registered_on, last_updated_on) VALUES
  (10, 3, 2, 1, 1, 2345, NULL, NULL, '2026-01-10', NULL),
  (10, 4, 1, 1, 1, 3456, '', NULL, '2026-01-10', NULL);

-- 翻訳者 (104) の関連サイト。person_sites の登録は、既存の (101, 1) より後。
INSERT INTO sites (id, name, url) VALUES (2, '鴎外の部屋', 'https://example.com/ogai');
INSERT INTO person_sites (person_id, site_id) VALUES (104, 2);

-- 備考が link.js のタグだけの作品 (10) と、空文字列の作品 (12)。
UPDATE works SET note = '<div id=link"></div><script type="text/javascript" src="../link.js"></script>' WHERE id = 10;
UPDATE works SET note = '' WHERE id = 12;

-- かなのページへの振り分け (現行サイトの規則。generator/kana.rs): 濁音、半濁音、カタカナで始まる読みは
-- 清音のひらがなのページに載せ、先頭のかぎ括弧は読み飛ばす。
--   公開中: 作品 21 (ぱ → は)、22 (メ → め)、23 (「う → う)。作業中: 作品 24 (ぶ → ふ)。
--   人物 108 (バ → は) は、作品 21 の著者。
INSERT INTO people (id, last_name, last_name_kana, last_name_en, first_name, first_name_kana, first_name_en,
                    born_on, died_on, copyright_flag, url, description, sortkey, sortkey2) VALUES
  (108, 'バニヤン', 'ばにやん', NULL, 'ジョン', 'じょん', NULL, NULL, NULL, false, NULL, NULL, 'バニヤン', 'しよん');
INSERT INTO works (id, title, title_kana, subtitle, subtitle_kana, kana_type_id, work_status_id, started_on, user_id, sortkey) VALUES
  (21, 'PANTOMIME', 'パントマイム', NULL, NULL, 1, 1, '2026-02-10', 1, 'ぱんとまいむ'),
  (22, '五月祭の朝', 'メーデーのあさ', NULL, NULL, 1, 1, '2026-02-11', 1, 'メーテーのあさ'),
  (23, '「ヴェニスに死す」解説', '「ヴェニスにしす」かいせつ', NULL, NULL, 1, 1, '2026-02-12', 1, '「うえにすにしす」かいせつ'),
  (24, '青い鷺', 'ブルーヘロン', NULL, NULL, 1, 3, '2026-05-05', 1, 'ぶるーへろん');
INSERT INTO work_people (work_id, person_id, role_id) VALUES (21, 108, 1), (22, 101, 1), (23, 101, 1), (24, 101, 1);
