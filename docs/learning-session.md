# 学習の引き継ぎ

2026-12-31 更新。Step 2-9 完了。次は 2-10 UART 受信。未回答の設問なし。

基板シルクに準拠。2回の実測で未押下4064～4070、SW1 3483～3488、SW2 3190～3193、両押し2820～2824。C版と単押し名称が逆。TxBuf は128バイトで表示最大36バイト。

## 次にすること

1. [学習計画](learning-plan.md) と [main.rs](../src/main.rs) を照合する。共有確認だけなら現在地、前回の測定値、次の作業を答えて終了する。
2. G431 とドライバの制御ピンは直結と本人確認。公式メイン基板 Rev.1.0 の U2 DRV8835 は MODE が 3.3 V（実機未実測）。TI 表4で PHASE/ENABLE モードの ENABLE Low はブレーキ。公式図の Nucleo は F303K8 なので G431 は D0/D12/D10/D11 とピン表で照合。

3. src/main.rs は SW1 で右輪を駆動する状態。次の実習は駆動処理を切り離して PA3 と C 版 UART 受信処理を確認する。

## Step 2-9 実習5-3（完了）

SW1 待ち後に左右の初期値を取得。右 PB6 Low、10%・500 ms 設定で本人が前進と停止を確認。右3回の差分は停止指令直後 −360、−362、−361、安定後 −372、−374、−374。左は全回0。cargo build --locked --offline 成功、motor_l_dir の unused_mut と unused_variables。左右同時駆動と逆方向の駆動は未確認。

## Step 2-9 実習5-2

logs/motors/teraterm.log の5回すべて左差分は負。左10%・500 ms 設定。停止指令直後から最後まで左はさらに4、11、12、12、12カウント減少。右は各回の停止後の表示中に変化なし。初回の差の理由は未確認。src/main.rs の prev_l が SW1 待ち前なので駆動直前に再取得し、必要なら停止後の値を別に記録。右前進は PB6 Low、左0%を維持する予定。cargo build --locked --offline 成功、motor_r_dir に未使用関連警告2件。右駆動は未実施。

## Step 2-9 実習5-1 当時の記録

src/main.rs に Released → Sw1 の待ち、待機表示、51周ごとのドット、開始表示を追加。本人から動作良好との報告。SW2・押したままのリセットは個別結果未報告。cargo build --locked --offline 成功、左右 DIR の警告4件。判定は各1サンプル。待機用 count が通常表示にも残る。

次は SW1 待ちの後、通常ループ前で左だけ10%を500 ms（案）で1回、直後に0%へ戻してから差分を表示。右は0%維持。まずビルドのみ。駆動中に UART やデバッグ停止を挟まない。

## Step 2-9 実習4完了、実習5-1開始時の記録

src/main.rs で左右 Duty 0% 設定後に両 CH1 を有効化。本人がブレーキと停止継続を確認。PB4・PB5 の波形は未報告。cargo build --locked --offline 成功、左右 DIR の未使用関連警告4件。非ゼロ出力は未実施。

Q5-1 set_high()、Q5-2 負で正解。始動 Duty は不明。本人提案の左10%、右0%で短時間1回を予定。時間は未決定。まず両側0%で ADC2・PA5 と SwitchState、classify_switch を復帰。エンコーダ初期化後、通常ループ前に未押下→SW1単押しの順で待ち、UART カウント開始を確認。押したまま起動と SW2 で開始しないことも確認。変更後のビルド・実機確認は未実施。

## Step 2-9 実習3完了

src/main.rs で右 PB6 Low、TIM17_CH1 PB5 も 20 kHz、Duty 0%。左右とも未有効。cargo build --locked --offline 成功。左右 DIR の unused_mut と unused_variables 計4件。書き込みなし。次は両側の Duty 0% 設定後に motor_l.enable() と motor_r.enable() を追加し再ビルド。車輪を浮かせ、起動時の動きと PB4・PB5 の Low を確認。非ゼロ出力は未実施。

## Step 2-9 実習2（ビルド成功）

src/main.rs で PA10 Low、PB4 TIM16_CH1 の Duty 0% を確認。cargo build --locked --offline 成功。motor_l_dir に unused_mut と unused_variables。実機未確認。補足問題は Duty 0% でも計数継続と正答。disable も計数継続で CC1E のみ解除し、Low 駆動と異なると説明。次は右 PB6・PB5 TIM17_CH1 も同様に初期化し、enable・書き込みなしでビルド。

src/main.rs の motor_l_pin の前で PA10 を C 版 GPIO 初期値 Low に設定。motor_l_pwm 初期化後に ch1() で可変借用し Duty 0% に設定。enable、書き込みなしでビルドのみ。右側と起動時の状態確認は後続。

## Step 2-9 実習1（完了）

本人と Codex がビルド成功を確認。motor_l_pwm に unused_mut と unused_variables の警告。実機未確認。

左 TIM16・PB4 を SimplePwm::new の CH1 に指定し、Hertz(20_000) で初期化。enable せず cargo build --locked --offline のみ。書き込みなし。Embassy 0.6.0 で TIM16/17 は TIM_1CH_CMP、GeneralInstance4Channel を実装。

## Step 2-9 問1（全問正解）

42.5 MHz、20 kHz、Low と回答。

C 版 Core/Src と usercodes/sac/motor を照合。左 PB4 TIM16_CH1・PA10 DIR、右 PB5 TIM17_CH1・PB6 DIR。GPIO 初期化時は両 DIR Low。CCR=0 で PWM 開始後、motorsInit のゼロ指令では左 High、右 Low。実機の停止条件は未確認。

タイマー入力 170 MHz、PSC=3、ARR=2124、上向き、PWM1、High 有効。Q1-1 分周後のクロックは何 MHz か。Q1-2 PWM 周波数は何 kHz か。Q1-3 CCR=0 のとき PWM ピンは High と Low のどちらか。分周比は PSC+1、CNT は 0～ARR、CNT < CCR の間 High。

## Step 2-8 実習1（完了）

src/main.rs で ADC 関連をコメントアウトし左右 Qei の count() を表示。cargo build --locked --offline 警告なし。logs/encoders/teraterm.log 最後の起動後 count 0～51 で左右とも前進減少、後進増加。左の両方向の折り返しを確認。右の折り返しは未観測。差分計算はログ上のみ。
補足問題は count(&self) の説明が正解。blocking_read の &mut self は ADC 本体、channel の可変借用はピンに対応すると補足。

## Step 2-8 問4（回答済み）

raw は65532と回答。65535 - 2 = 65533 と訂正。delta = -3、2 → 1 → 0 → 65535 は正解。

問2と同じコードで prev: u16 = 2、now: u16 = 65535。変化量の絶対値は32768未満。raw と delta を求め、カウンタの動きを矢印で示す。

## Step 2-8 問3（回答済み）

raw = 65532、delta = -4 と回答。65532 の符号変換は正しい。65533 - 2 = 65531 なので実際は -5 と説明。

問2と同じコードで prev: u16 = 2、now: u16 = 65533 に変更。変化量の絶対値は32768未満。raw と delta はそれぞれいくつか。

## Step 2-8 問2（回答済み）

raw = 65533 は正解。delta は -2 と回答。変換対象は now ではなく raw で、65533 - 65536 = -3 と解説。

変化量の絶対値は32768未満。Q2-1 raw はいくつか。Q2-2 delta はいくつか。

```rust
let prev: u16 = 1;
let now: u16 = 65534;
let raw = now.wrapping_sub(prev);
let delta = raw as i16;
```

## Step 2-8 問1（回答済み）

Q1-1、Q1-2 は +3、-3 と回答。65535 と 0 の間も1カウントなので +4、-4 と解説。Q1-3 は範囲とメモリ効率に着目。u16 と i16 は同じ2バイトで、符号で増減を表せる点を補足。

C 版 main.c、tim.c、motor.c とピン表を確認。左 TIM1（PA8、PA9）、右 TIM4（PA11、PA12）。TI12、ARR=65535。前進時の増減は未実測。

0～65535 のカウンタで、測定間の変化は絶対値が32768未満。増加を正、減少を負として、符号付きの変化量を答える。

- Q1-1 前回 65534、今回 2。
- Q1-2 前回 2、今回 65534。
- Q1-3 前回値と今回値を u16 で保持し、変化量を i16 で表す利点は何か。

## Step 2-7 問2（両問正解）

左右を u16 で定義し、left: left、right: right で初期化、marker.right で取得。省略記法を紹介。実習2完了。src/main.rs で MarkerRaw の各フィールドに blocking_read の結果を直接格納し、markers.left と markers.right を表示。cargo build --locked --offline 警告なしで成功。本人が実機で従来と同じ UART 表示を確認。任意の復習は u16 の left を MarkerRaw { left, right } に渡した後、let a = left; let b = marker.left; が通るか（未回答）。

補足。CYCLES12_5 の単独 import は削除済み。cargo build --locked --offline が警告なしで成功。rust-analyzer の補完確定時の自動 import は既定で有効。今回の追加原因は未確定。設定変更なし。

左右の生値 left、right は u16。Q2-1 フィールドの型を、Q2-2 初期化と右の値を取り出す式を埋める。

```rust
struct MarkerRaw {
    left: ___,
    right: ___,
}
// ループ内
let marker = MarkerRaw { left: ___, right: ___ };
let r = ___;
```

## Step 2-7 問1（回答済み）

- Q1-1 PF0、PF1 と可変借用は正解。ピンでメソッドを呼んでいたため、左は adc1、右は adc2 で呼ぶと説明。
- Q1-2 コンパイル不可は正解。多重借用と回答したため、p.ADC2 のムーブと読み取り時の一時的な可変借用を区別した。
- 実習1完了。C 版とピン表、src/main.rs を照合。左 PF0 は ADC1、右 PF1 はラインと ADC2 を共用。本人の UART 実測は黒（32～34、52～54）、左白（482～528、49～52）、右白（34～37、327～518）。走行時は未確認。cargo build --locked --offline 成功、6行目の CYCLES12_5 未使用警告1件。

既存の adc2 を使い、adc1 の初期化を戻した前提。今回は両方ともラインと同じサンプル時間で順に読む。

```rust
let mut left_pin = p.___;
let mut right_pin = p.___;
// ループ内
let left = ___.blocking_read(&mut left_pin, SampleTime::CYCLES12_5);
let right = ___.blocking_read(&mut right_pin, SampleTime::CYCLES12_5);
```

- Q1-1 空欄4つを埋める。
- Q1-2 ライン用に既に Adc::new(p.ADC2, Default::default()) を呼んでいる。右用に同じ式をもう一度書くとコンパイルできるか。所有権から説明する。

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
