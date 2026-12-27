#!/usr/bin/env bash
# 日付を指定してプレビューを作る。公開日より前に、その日のサイトを確かめるために使う。
#
#   preview-build.sh 2027-01-01
#
# 出力先と設定は、管理画面(sysadmin)の「ビルドのみ」と同じ（/app/build-preview、転送しない）。
# 定時ビルド(/app/build)と公開サーバには触れない。
# 管理画面の「ビルドのみ」を押すと、プレビューは今日の日付のものに戻る。
set -euo pipefail

DATE="${1:?usage: preview-build.sh YYYY-MM-DD}"
if ! [[ "${DATE}" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]]; then
  echo "日付は YYYY-MM-DD で指定してください: ${DATE}" >&2
  exit 2
fi

# 「ビルドのみ」と同じ出力先に書くので、同じロックで重ならないようにする。
CONTROL_DIR="${KOMADOME_CONTROL_DIR:-/var/run/komadome-rs-control}"
mkdir -p "${CONTROL_DIR}"
exec 9>"${CONTROL_DIR}/build.lock"
if ! flock -n 9; then
  echo "プレビューのビルドが実行中です。終わってからやり直してください" >&2
  exit 1
fi

KOMADOME_BUILD_DATE="${DATE}" \
KOMADOME_CONFIG=config/komadome.preview.toml \
KOMADOME_BUILD_DIR=/app/build-preview \
DO_RSYNC=0 \
  /usr/local/bin/run-build.sh
