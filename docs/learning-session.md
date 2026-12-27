# 学習の引き継ぎ

2026-12-28 更新。Step 2-6 完了。次は 2-7 マーカー。未回答の設問なし。cargo build --locked --offline 成功、警告なし。全面白黒と19 mmテープで LL、LC、RC、RR の順を確認。平均値は学習計画に記録。

基板シルクに準拠。2回の実測で未押下4064～4070、SW1 3483～3488、SW2 3190～3193、両押し2820～2824。C版と単押し名称が逆。TxBuf は128バイトで表示最大36バイト。

## 次にすること

1. [学習計画](learning-plan.md) と [main.rs](../src/main.rs) を照合する。共有確認だけなら現在地、前回の測定値、次の作業を答えて終了する。
2. src/main.rs ではスイッチと電圧処理、ADC1 初期化がコメントアウト中。C 版とピン表で左 PF0（ADC1）、右 PF1（ADC2）を照合し、ADC1 初期化を戻して ADC2 は共用する。実機で左右を個別に確認し、測定値を構造体にまとめる。

## Step 2-6 問1

ADC2 の取得順は RR、RC、LC、LL。仮の値は `let raw: [u16; 4] = [3500, 3100, 900, 600];`。

- Q1-1 左から LL、LC、RC、RR の順になるよう `let line = [raw[__], raw[__], raw[__], raw[__]];` を埋める。
- Q1-2 `&line[1..3]` に含まれる値と要素数は？

## Step 2-5 実習3 問3

既存の `buzzer.disable();` の直後に次を追加すると仮定。ch2 と set_frequency はどちらも &mut self を取る。

```rust
buzzer_pwm_timer.set_frequency(Hertz(2000));
buzzer.set_duty_cycle_percent(25);
```

可変借用の競合を正しく予想。変更後に元の buzzer を再使用するため借用が続く。disable 自体は借用を終了させない。

## Step 2-5 実習2 問2

embassy-stm32 0.6.0。TIM3 CH2、PA4 のみ使用。各 ch は Option。PwmPin の型引数 T、C はタイマーとチャンネル。TimerPin<T, C> が必要。

```rust
let pin = PwmPin::new(p.PA4, OutputType::PushPull);
let mut pwm = SimplePwm::new(p.TIM3, ___, ___, ___, ___, Hertz(1000), Default::default());
```

- Q2-1 CH1～CH4 の空欄を Some と None で埋める。
- Q2-2 同じ pin を CH2 の代わりに CH1 の引数に置くとコンパイルできるか。理由は？

## Step 2-5 問1

TIM3 入力 170 MHz、PSC = 169。分周比は PSC + 1。上向きに 0 から ARR まで数え、CNT < CCR2 の間 High。C 版は発音時に ARR = periodUs - 1、CCR2 = periodUs / 2 とする。

- Q1-1 分周後 1 MHz、1カウント 1 µs は正解。
- Q1-2 1 kHz のとき periodUs = 1000、ARR = 999 で正解。
- Q1-3 50% と 25% に 499、249 と回答。比較値から 1 を引く誤りを解説し、500、250 に訂正。CCR2 のみの変更では Duty が変わり周波数は一定と正答。

## Step 2-4 実習2（完了）

ADC1・PB0 と ADC2 を併用。src/main.rs のオフセットを 0 V に変更後、cargo build --locked --offline 成功。追加ログでテスターとの差は3点の平均値で最大約 8.5 mV。詳細は学習計画。分圧は1/3、測定位置と基準電圧は未確認。電圧表示を `{:.3}` に修正後、ビルド成功。本人が実機で小数点以下3桁の UART 表示を確認。

## Step 2-3 問1（全問正解）

3100 は SW1、3500 は SW2、3268 は未押下、12ビット値は u16 と回答。しきい値と一致したときの誤判定の可能性を補足。

C 版 usercodes/sac/uisw/uisw.c の343行付近を読む。raw < 2658 はエラー、2658 < raw < 2935 は同時押し、2935 < raw < 3268 は SW1、3268 < raw < 3710 は SW2、それ以外は未押下。Q1-1 は 3100 と 3500 の判定、Q1-2 は 3268 ちょうどの判定と理由、Q1-3 は 12 ビットの ADC 生値を u8 と u16 のどちらで保持するかと理由。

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
