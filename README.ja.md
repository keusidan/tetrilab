# TetriLab

TetriLab は、Rust + egui/eframe で作っているデスクトップ向けのテトリス練習エディタです。
主な参考元として four-tris と solution-finder を参照し、tetris-fumen は直接利用しています。

- four-tris: https://github.com/fiorescarlatto/four-tris
- solution-finder: https://github.com/knewjade/solution-finder
- tetris-fumen: https://github.com/knewjade/tetris-fumen

このプロジェクトは直接移植ではありません。練習・編集・探索に役立つ考え方を参考にしつつ、Rust 製のデスクトップアプリとして再実装しています。

## 機能

- 標準 10x20 の盤面エディタ、中央UI全体の一括拡大・縮小
- マウスによるブロック描画と削除
- ミノ色パレット、ガベージ、ハイライトセル
- Comp 機能: 一筆で描いた有効な 4 ブロックを対応するミノ色へ変換
- 盤面操作: 全消去、ライン消去、上下シフト、左右ロール、ミラー
- 現在ミノを含む色付きキューとホールドの編集（7ミノごとの区切り表示）
- テト譜文字列またはURLから先頭ページの盤面を取り込み
- 7-bag、14-bag、ランダムバッグ、固定リストによるキュー生成
- Undo / Redo、プレイ中のミノ単位 Undo / Redo
- 状態のコピー / 貼り付け
- 盤面のJPEG、操作履歴GIF、色付き1ページテト譜への出力
- ファイルまたはクリップボードからの画像取り込み
- ヘッダーの国旗による英語 / 日本語切替、左右パネルの折り畳み
- キーコンフィグや操作速度などの設定保存
- TETR.IO PLUS スキン / SFX ZIP の永続インポート

## スキンと SFX

Settings の **TETR.IO PLUS ZIPをインポート** から、スキンまたは SFX の ZIP を選択できます。ミノ / ゴースト用 PNG と WAV 効果音を自動判別し、対応ファイルをユーザーデータ領域へ安全に展開して、その場で適用します。追加したパックは再起動後も選択できます。同じ名前のパックを再度読み込んだ場合は、既存データを上書きせず別の項目として保存します。

スキン欄には組み込みの Default とインポート済みパックだけを表示します。SFX 欄には Default（カスタム効果音なし）とインポート済みパックを表示します。256x256 の unconnected スキン、1024x1024 の connected スキン、任意の 512x512 ghost atlas、UHD 倍率、および従来の 372x30 strip に対応しています。

保存先は Windows では `%APPDATA%/TetriLab/assets`、Linux では `~/.local/share/tetrilab/assets`（または `$XDG_DATA_HOME/tetrilab/assets`）、macOS では `~/Library/Application Support/TetriLab/assets` です。`TETRILAB_DATA_DIR` で親ディレクトリを変更できます。

## プレイモード

- Training: 自由練習
- Cheese: 自動補充を設定できるガベージ練習
- Wide Practice: 両端を埋めた wide 練習
- Master: 20G モード
- Board Clear Practice: PC 風のバッグ状態練習

## ゲーム操作

- 左右移動、ソフトドロップ、ハードドロップ、ホールド
- 右回転、左回転、180 度回転
- ゴーストピース
- SRS、SRS+ (TETR.IO)、ALLSPIN (TETR.IO)、シンプル回転、回転なし
- DAS、ARR、DCD、SDF、先行入力、DAS キャンセル、同時押し優先設定
- 接地猶予
- Top out 判定
- ライン数、攻撃値、ミノ数、APP、PPS、タイマー、消去内容の表示

## モード仕様

### Cheese

Cheese mode では、指定した段数のガベージを維持できます。Auto cheese が有効な場合はライン消去後に補充され、無効な場合はコンボが途切れたタイミングで補充されます。穴の移動確率と、穴になり得る列を設定できます。

### Wide Practice

左右の外側 3 列が常に埋まります。中央には開始時にランダムな 3 ブロックが置かれます。消し続けているコンボが途切れると top out になります。

### Master

Master mode では常時 20G がかかります。接地しているミノは、最後の移動/回転から 1 秒経過するか、20 回転すると確定します。

### Board Clear Practice

Board Clear Practice は four-tris の PC mode の考え方を参考にしています。1〜7 を選ぶと、対応する PC 回数向けのバッグ残り状態にキューを再構築します。

## Solver

Board Clear / All Clear の判定は外部の PC ソルバーで行います。[tetris-finger](https://github.com/keusidan/tetris-finger)（solution-finder の `path` を Rust で書き直したもの。引数は同じで、出力はテト譜。TetriLab が手順に変換して読みます）があればそれを使い、なければ knewjade/solution-finder を java で実行します。TetriLab は `target/sfinder/` に一時的な `field.txt` と `patterns.txt` を書き出し、バックグラウンドでソルバーを実行するため、探索中も UI が固まりにくい構成です。

tetris-finger は `../tetris-finger/target/release/tetris-finger` と `vendor/tetris-finger/target/release/tetris-finger` を探します（`TETRILAB_FINGER_BIN` で明示も可）。solution-finder の jar は `vendor/solution-finder/release/sfinder.jar` または `vendor/solution-finder/build/libs/solution-finder-1.43.jar` に配置してください（`TETRILAB_SFINDER_JAR` で明示も可）。`TETRILAB_SOLVER=java` で solution-finder を強制できます。

起動セッション内の探索履歴は、`knewjade/tetris-fumen` が直接生成する1ページの v115 文字列を盤面キーとして管理します。ミノ列は盤面クリアに必要な個数と hold 交換用の1個だけに制限し、それより後ろの無関係なキューは履歴キーへ保存しません。

TetriLab を起動する前に、取得した tetris-fumen を一度ビルドしてください。Fumen の生成には Node.js が必要です。

```bash
cd vendor/tetris-fumen
npm install --legacy-peer-deps
npm run build
```

## 開発

チェック:

```bash
cargo fmt
cargo check
```

アプリ起動:

```bash
cargo run
```
