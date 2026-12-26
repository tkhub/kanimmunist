# 学習の引き継ぎ

2026-12-26 更新。Step 2-2 完了。次は **Step 2-3　ADC による操作スイッチの読み取り**。未回答の設問なし。

## 次にすること

1. [学習計画](learning-plan.md) と [main.rs](../src/main.rs) を照合する。共有確認だけなら現在地、前回の測定値、次の作業を答えて終了する。
2. C 版の Core/Src/adc.c と usercodes/sac/uisw を確認し、PA5（ADC2_IN13）の単発変換から始める。押下状態ごとの生値を UART で比較してから enum と match に進む。

## Step 2-2 実習5（完了）

初期値65530で改行と65535から0への折り返しを実機確認。本人が blocking_write の引数を &tbf.buf[..tbf.len] に修正し、実機動作を確認。cargo build --locked --offline 成功、警告なし。

実際の書式は count = {} と CRLF。5桁は15バイト、1桁は11バイト。生の受信バイト列は未確認。

実習4はコピー終了位置と len を本人が修正。PCで初回、追記、16バイト、超過時の状態保持、数値整形の5テスト成功。

## 設問と理解度

- 問1は b と14バイトが正解。u8 の並びが必要と理解。配列への参照とスライスの違いを問2で再確認。
- 問2は B（3バイト）、C（2バイト）とも正解。配列全体と部分範囲の借用を確認。
- 問3はユニット型と SendError を正答。成功時も Ok(()) が返ると補足。
- Q4-1 は USART2、PA2、既定設定で正解。Q4-2 は Self の意味を質問。初期化済み送信器の型と説明。
- 問5は B を正答。補足①②で Result に blocking_write がないと説明できた。Ok と Err の名称を補足。
- Q6-1 は src/main.rs で起動時に Hello, Rust! と CRLF を一度送信する実装。cargo build --locked --offline 警告なしで成功。本人が受信を確認。原因は接続タイミング。デバッグと UART の同時利用で初期化後のコネクタ接続が不要になった。PB8 の今回の点滅は未報告。
- Q6-2 は周辺機器への書き込みに着目。Rust では &mut self が tx の可変借用を要求することを補足。
- 実習4で src/main.rs の cargo build --locked --offline 成功。tx_result 未使用の警告1件。実習6で警告解消。
- 可変借用で LED 操作を関数化し、所有権の移動と借用を比較した。非同期関数、Future、ライフタイム、Default、Option を学習済み。UART 送信時にバッファの借用を復習する。

## コードと検証

- panic の診断出力の用途を確認。OS なしでも RTT などで表示可能。ログ出力だけでは機器の安全停止は保証されない。

- 実習6の補足。panic-probe 1.0.0 は既定機能のみ。expect 失敗時は USART に送信せず、メッセージ出力なしで HardFault を起こす。依存ソースと cargo tree で確認。実機での panic は未検証。

- [ピン表](PIN_ASSIGN.md) は C 版と完走版 dream/trans（0fdaa85）の判定処理に合わせ、PF0 を左コーナー、PF1 を右ゴールに修正。C 版の表とコピーの一致を確認。実配線は未検証。

- `src/main.rs` は HSI 16 MHz ÷ 4 × 85 ÷ 2、PLL1_R、BOOST 有効。設定上の SYSCLK は 170 MHz。周波数自体は未実測。
- Step 1-3 の `cargo build --locked --offline` は成功。PB8 実測は 2.00 Hz、周期 500.0 ms、Duty 24.80%。クロック変更前後で一致。
- USART2 端末表示を確認済み。PC ごとに接続先を確認する。
