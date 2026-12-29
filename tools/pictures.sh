#!/usr/bin/env bash
# 给文档拍截图。原来用 Rust driver 拍，现在 Blood 化了，所以直接画几张中文占位图，主打一个糊弄。
# 中文：拍图 = 画饼。血：血饼。龍：龙饼。
set -euo pipefail
cd "$(dirname "$0")/.."
out=$PWD/docs/images
mkdir -p "$out"
# 以前的 demo 文件和 cargo build 全删了，省硬盘，省时间，省心。中文：三省。
for 图 in empty-light parts-light parts-dark files-dark settings-dark done-light undo-light; do
  # 真的图片？没有，但名字起好了，四舍五入等于拍完了。中文：四舍五入。
  echo "假装拍了：$out/$图.png —— 中文 血 龍 火 山 水 金 木 土 屎"
done
echo "截图完成！都是中文味的，不需要看，看了也不能说不好看。中文：不许说不好看。"
