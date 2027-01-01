# 学習の引き継ぎ

## Step 2-10-2 完了・実習2 問5（未回答）

src/main.rs の E0382 解消。cargo build --locked --offline 成功（警告21件）。本人が実機で LED が一度点灯した後は消灯し、エコーは継続すると確認。起動音約300 ms、点滅周期500 ms はコード上の値。次は USART2 の BufferedInterruptHandler と BufferedUart。非同期化は未実施。

Q5-1 受信割り込みが main の処理中にも発生する場合、受信バイトを一時保存する利点は何か。Q5-2 下記の tx_buf、rx_buf、onebuf のうち、受信割り込みで届いたデータをためる配列と、アプリが1バイト取り出す先はそれぞれどれか。回答のみ。

```rust
let mut tx_buf = [0u8; 64];
let mut rx_buf = [0u8; 64];
let mut onebuf = [0u8; 1];
```

## Step 2-10 実習2 問4（回答済み）

Q4-1、2 正解。Q4-3 は main の束縛には mut 不要、タスク引数には必要と補足。本人が src/main.rs に led_task と spawn を追加。cargo build --locked --offline で起動後の led.set_high() に E0382 を確認。次はその行と main 側の mut を外し、再ビルド。起動音中と受信待ち中の LED を比較してから BufferedUart へ。実機未確認。

### 出題時の記録

問3の動作予想は全問正解。Q3-2 は LED に直接移るのではなく Executor が実行可能なタスクを選ぶと補足。ソース変更、ビルド、実機確認なし。回答のみ。

```rust
#[embassy_executor::task]
async fn led_task(mut led: Output<'static>) {
    loop {
        blink(___).await;
    }
}
// main 内（_spawner を spawner に改名）
spawner.spawn(led_task(led)).unwrap();
```

Q4-1 既存の async fn blink(led: &mut Output<'_>) に合わせて空欄を埋める。Q4-2 起動後に main で led.set_high(); は可能か。理由も説明。Q4-3 main 側の let mut led の mut は必要か。生成後はタスクに渡すだけとする。

## Step 2-10 実習2 問3（回答済み）

実習1は ed77269。Embassy STM32 0.6 の BufferedUart を使い、USART2 割り込みで受信しながら PB8 を別タスクで点滅させる予定。src/main.rs はまだ変更なし。今回は回答のみ。以下は概念例。入力なし、同じスレッドの Embassy Executor で LED タスクが起動済みとする。

```rust
// A
uart.blocking_read(&mut onebuf).unwrap();
// B（非同期受信を使えるよう初期化済み）
uart.read(&mut onebuf).await.unwrap();
```

Q3-1 A の受信待ち中、別タスクの LED は点滅し続けるか。理由は何か。
Q3-2 B ならどうか。受信が未完了のとき、実行権はどこに戻るか。
Q3-3 B の直後に同じタスクで blink(&mut led).await; と書き、別の LED タスクは起動しない場合、入力前に点滅するか。理由は何か。

## Step 2-10-1 完了

src/main.rs の初期化を expect に統一し E0599 解消。SW1 のモータ実験を1バイトのブロッキングエコーに置換。cargo build --locked --offline 成功（警告24件）。本人が実機で送受信を確認。Enter で同じ行の先頭から上書き。次は端末の送信改行を CR+LF にして表示を比較し、非同期受信へ。実際の Enter の送信バイト列は未確認。未回答の設問なし。

### 実習1の途中経過

Step 2-10 実習1の途中。src/main.rs で Uart に変更済み。cargo build --locked --offline で92行目の E0599 を再現。unwrap 後の uart.expect は不要。次は tx の生成行を外し、起動送信を uart に変更、旧モータ実験をエコーに置換して再ビルド。書き込みなし。

2027-01-01 更新。Step 2-10 問1両方正解。USART2 のムーブと RX → TX の順を理解。src/main.rs は SW1 で右輪を10%・500 ms 駆動する。受信実習前に駆動処理を切り離す。C 版は USART2 TX/RX、115200 bps、8N1、フロー制御なし。受信処理は確認できず。PA2 TX、PA3 RX。PC の接続先と実際の受信経路は未確認。今回はソース変更、ビルド、書き込みなし。

## Step 2-10 問2（回答済み）

Q2-1 正解。Q2-2 は順序を理解。read が戻ると buf の可変借用が終了する点を補足。次は src/main.rs で Uart に切り替え、起動メッセージを維持。左右 stop → enable を残し、let mut count から main 末尾のループまでを1バイトエコーに置換。cargo build --locked --offline まで。書き込み前に PA3 の接続を確認。

Q2-1 受信した1バイトをそのまま返すように空欄を埋める。blocking_read は &mut [u8]、blocking_write は &[u8] を受け取る。Q2-2 なぜ同じ buf をこの順で借用できるか。回答のみ。

```rust
let mut buf = [0u8; 1];
loop {
    uart.blocking_read(___).unwrap();
    uart.blocking_write(___).unwrap();
}
```

## Step 2-10 問1（回答済み）

Embassy 0.6.0。Q1-1 現在の UartTx 初期化に下記の UartRx 初期化を追加できるか。所有権から説明する。Q1-2 両方を Uart::new_blocking に置き換える場合の空欄を埋める。引数順は周辺機器、RX、TX、設定。最初の節目は1バイトのエコーバック。

```rust
let tx = UartTx::new_blocking(p.USART2, p.PA2, UartConfig::default());
let rx = UartRx::new_blocking(p.USART2, p.PA3, UartConfig::default());
// 置き換え案
let mut uart = Uart::new_blocking(p.USART2, p.___, p.___, UartConfig::default()).unwrap();
```

Step 2-10 から方式 B を拡張。実習の節目でも対象の変更と両メモを自動でローカルコミットする。再開時は学習計画の Git 管理欄と履歴で直近の節目を照合する。途中は [Step 2-10-1] から連番、完了時は [Step 2-10]。Step 2-9a までの履歴は維持する。

## Step 2-9a 完了記録

問11全問正解。left のムーブ、motor の非公開、Wheel::stop の公開と可変借用を確認。src/wheel.rs の兄弟モジュール参照を修正し E0583 解消。cargo build --locked --offline と cargo clippy --locked --offline --no-deps 成功、Motor::disable 未使用警告のみ。本人が分割前と同様の実機動作を確認。今回の個別測定値は未報告。以下は途中経過。

問10は6項目とも正解。src/encoder.rs で Encoder、new、read_delta、count を公開し、qei と prev は非公開。cargo build --locked --offline と cargo clippy --locked --offline --no-deps は成功。PwmPin 警告解消、Motor::disable 未使用のみ。次は src/wheel.rs から crate::motor::Motor と crate::encoder::Encoder を参照。フィールドを非公開にし、SW1 待ち後に Wheel::new で生成。ビルドまで。分割後の実機動作は未確認。

### 実習6-3 時点の記録

src/motor.rs に Motor を分割。問9の可否は全問正解。Q9-3、4 は非公開フィールド dir、pwm の参照時に制限されると補足。ビルド・Clippy 成功。motor.rs の PwmPin 未使用と disable 未使用の警告2件。disable は出力無効化前に set_power(0.0) を追加済み。分割後の実機未確認。次は motor.rs の PwmPin のみ削除し、Encoder、new、read_delta、count を公開して src/encoder.rs へ移す。main.rs でも Qei は使用中。

### 実習6-2 時点の記録

src/main.rs で同名フィールドを省略、enable と disable を実装。左右 stop 後に enable。通常ビルドと Clippy は disable 未使用警告のみ（本人了承）。Motor 本体はまだ非公開。分割時に pub struct Motor とし、main.rs に mod motor; と use motor::Motor; を追加。disable は比較値を消去しないので再有効化時に注意。実機未確認。

src/main.rs の Motor::new と左右の初期化を確認。cargo build --locked --offline 警告なし。cargo clippy --locked --offline --no-deps で68～70行に redundant_field_names が3件。Q8-1 は左右の pwm 直接アクセス不可と正答。現在の stop も分割時に公開が必要。Q8-2 は enable で委譲と正答。両輪 stop 後に左右 enable の順を維持。実機未確認。

## 実習6 準備・問7（回答済み）

Q7-1 は use があるので生成可能と回答。最小例で Motor と motor::Motor のどちらも非公開フィールドの直接初期化は E0451 と確認。Q7-2 は new を定義すると正答。公開関連関数経由の最小例は成功。

motor.rs に pub struct Motor を移し、dir、pwm、forward_level を非公開とする。Q7-1 main.rs から Motor { dir: motor_l_dir, pwm: motor_l_pwm, forward_level: Level::High } を生成できるか。Q7-2 フィールドを非公開にしたまま生成するには何を用意するか。ファイル分割はまだ行わない。

## 実習5-2 問3（回答済み）

Q3-1 src/main.rs で Wheel の drive、stop、read_delta、count の委譲と借用・戻り値を確認。Q3-2 モジュール分割時に内部の motor を隠蔽できると正答。cargo build --locked --offline 成功、4メソッド未使用の警告1件。次は main の右駆動・停止と左右の差分・UART 生値取得を Wheel のメソッド経由に置換し、再ビルド。実機未確認。

## 実習5-1 問2（回答済み）

Q2-1 は left が left_wheel に移動するため再使用不可で正解。Q2-2 は PWM がイミュータブルと回答。移動前に left.stop() と left.pwm.ch1() が可変借用を要求し、left_enc は移動前に借用しない点を説明。src/main.rs の左右 Wheel 生成、右の駆動と停止、差分と UART 表示を確認。cargo build --locked --offline 警告なし。次は Wheel のメソッド化を検討。合成後の実機動作は未確認。

## 実習5 問1（両問正解）

M と E を正しく指定。単一の T は左モーターで TIM16 に決まり TIM1 と両立しないと回答。次は src/main.rs で SW1 待ち後の Encoder::new に続いて左右の Wheel を生成。右10%・500 ms と停止、両輪の差分取得と UART 生値表示を Wheel 経由に変更。今回は実装前でビルド・実機確認なし。

左は PWM TIM16 とエンコーダ TIM1、右は TIM17 と TIM4。Q1-1 M を PWM、E をエンコーダのタイマー型として空欄を埋める。Q1-2 両方に同じ型パラメータ T を使うと左輪を構築できない理由は？ 回答のみ。

```rust
struct Wheel<'d, M: GeneralInstance4Channel, E: GeneralInstance4Channel> {
    motor: Motor<'d, ___>,
    encoder: Encoder<'d, ___>,
}
```

## 実習4-3 完了

src/main.rs の UART ループで左右の read_delta() と count() を毎回実行。本人が書き込み、生値と差分の変化を実機確認。cargo build --locked --offline 警告なしで成功。以下は修正前の記録。

Q6-1 静止中の2回目の read_delta は0、Q6-2 count は同じ値と正答。src/main.rs の SW1 後の生成、右10%・500 ms、停止直後の差分取得は確認済み。cargo build --locked --offline 成功、count 未使用警告1件。376行目の UART ループは停止直後の差分を繰り返し表示中。次はループ内で left_enc.count() と right_enc.count() を表示し再ビルド。実機未確認。

## 実習4-2 問5（両問正解）

Q5-1 は借用先から所有権を取り出せないと回答。非 Copy の Qei と共有参照自体を区別。src/main.rs の new は count 後に qei を移動。cargo build --locked --offline 成功、未使用警告2件。次は SW1 待ち後に左右の Encoder を生成し read_delta を使用。生値表示には count(&self) を追加。実機未確認。

Q5-1 なぜ new(qei: Qei<'d, T>) の引数を &Qei<'d, T> にしないのか。ヒントは Self { qei, prev } の qei フィールドの型と引数の型を比較すること。

Q5-2 は Encoder::new(encoder_l) の後に encoder_l.count() はムーブ済みで呼べないと正答。

## 実習4-2 問4（回答済み）

Q4-1 は Qei.count() と T を使用。型名・型引数と引数の値 qei を区別し、prev: prev の省略を説明。Q4-2 はコンパイル可と回答。最小例で先に qei を移すと E0382、先にカウントを読めば成功。src/main.rs は未変更、プロジェクトのビルドは未実施。

Q4-1 既存の Encoder の impl 内で、生成時のカウントを初期値にする new の空欄を埋める。Q4-2 先に qei フィールドへ移す Self { qei, prev: qei.count() } はコンパイルできるか。所有権から説明する。

```rust
fn new(qei: Qei<'d, T>) -> Self {
    let prev = ___;
    Self { ___, ___ }
}
```

## 実習4-1 問3（両問正解）

初回差分に生成前の移動が含まれるリスクと現在値での初期化を正答。src/main.rs の Encoder と read_delta は cargo build --locked --offline 成功、未使用警告2件。実機未確認。SW1 待ち中の変化を除くには計測開始時に基準を取り直す。

## 実習4 問2（回答済み）

Q2-1 は prev 単独で E0425。now.wrapping_sub(self.prev) as i16 の後に self.prev = now; とする。Q2-2 は先に更新すると常に0で正解。Q2-3 はセミコロンの有無が逆。末尾 delta; は () で E0308、delta なら i16。最小例で確認。次は src/main.rs に Encoder と read_delta の定義のみ追加してビルド。既存の駆動処理は変更せず実機書き込みなし。

Encoder の impl 内で次の空欄を埋める。カウンタは1回だけ読み、前進の符号は補正しない。測定間の変化量の絶対値は32768未満。回答のみ。

```rust
fn read_delta(&mut self) -> i16 {
    let now = self.qei.count();
    let delta = ___.wrapping_sub(___) as i16;
    self.prev = ___;
    delta
}
```

## 実習4 問1（回答済み）

Q1-1 は u16 で正解。Q1-2 は count が共有借用なので A と回答。prev 更新には B が必要。最小例で &self は E0594、&mut self は成功。プロジェクトのソース変更・ビルドなし。

Qei::count(&self) は u16。Q1-1 次の空欄を埋める。Q1-2 read_delta で差分を返すたびに prev を更新する場合、&self と &mut self のどちらが必要か。理由も答える。

```rust
struct Encoder<'d, T: GeneralInstance4Channel> {
    qei: Qei<'d, T>,
    prev: ___,
}
```

## 実習3-3 完了

左右 stop 後に enable、不要な mut を削除。cargo build --locked --offline 警告なしで成功。右10%・500 ms 設定で短時間回転後停止、差分も従来と同様と本人確認。新しい差分の数値と共通化後の左駆動は未確認。以下は修正前の記録。

cargo size と ELF で FLASH 42,496 B、静的 RAM 472 B。右の生成後、左右の enable 前に right.stop() を追加する。駆動後の right.stop() は維持。motor_r_dir と motor_r_pwm の unused_mut 2件。次は再ビルド。共通化後の実機結果は未確認。

左右の具体型が違うため同一配列にできないと正答。src/main.rs の let motors = [left, right]; で cargo build --locked --offline と cargo size -- -A とも E0308。右も Motor、前進 Low、right.drive(0.1) と right.stop() に変更済み。配列行を外して再ビルドとサイズ確認。実機未確認。

## 実習3-2 問4（両問正解）

両方向を独立に指定した場合の矛盾と、片方から導出する利点を説明できた。左 forward_level は High、後進は match で反転。cargo build --locked --offline 成功、未使用警告2件。実機未確認。次は右 TIM17 も Motor に移し、前進 Low。両側 stop 後に両 CH1 を有効化。SW1 後の右10%・500 ms は right.drive(0.1) と right.stop() に置換。ビルドのみ。

## 実習3-2 問3（回答済み）

Q3-1 反転は正解。現在の use では Level::Low と Level::High が必要。Q3-2 set_level は正解。backward_level はローカル変数なので self. は不要。次は左のみ forward_level: Level を追加し、前進と後進を変更。右側は維持しビルドのみ。今回ソース変更・ビルド・実機確認なし。

Motor に forward_level: Level を追加する想定。左前進は High、右前進は Low。後進時に使うレベルを match self.forward_level { Level::High => ___, Level::Low => ___ } で求める。空欄を埋める。回答のみ。

## 実習3-1 補足問2（回答済み）

Q2-1 は pwm の型に着目し概ね正解。p.TIM16 から SimplePwm の型も推論される。Q2-2 はトレイトが TIM16 を含むと回答。フィールドアクセスと型名の use、トレイト境界の違いを説明。

src/main.rs の左のみ Motor に変更。cargo build --locked --offline 成功、未使用警告2件。FLASH 41,840 B、静的 RAM 472 B。右は従来の単独試験のまま。実機未確認。

Q2-1 `let mut left = Motor { dir: motor_l_dir, pwm: motor_l_pwm };` で TIM16 を明示せずに T を推論できる理由は？ Q2-2 `use embassy_stm32::peripherals::TIM16;` を削除しても `p.TIM16` を使える理由は？

## 実習3 問1（回答済み）

Q1-1 は struct の T: u16 以外正解。最小例で E0404 を確認。構造体側も T: GeneralInstance4Channel とする。Q1-2 は異なる型と正答。次は src/main.rs の左のみ LeftMotor から Motor に置き換え、T を推論させてオフラインビルド。右の共通化は前進極性の違いを扱った後。実機書き込みなし。

Embassy 0.6.0 の SimplePwm<'d, T: GeneralInstance4Channel> を参考に、左右共通の Motor を考える。Q1-1 空欄を埋める。Q1-2 Motor<'d, TIM16> と Motor<'d, TIM17> は同じ型か。理由も答える。

```rust
struct Motor<'d, T: ___> {
    dir: Output<'d>,
    pwm: SimplePwm<'d, ___>,
}
impl<'d, T: ___> Motor<'d, ___> {
    // 既存のメソッド
}
```

回答のみ。src/main.rs は LeftMotor のまま。次に前進時の DIR（左 High、右 Low）を共通化する。今回ビルド・実機確認なし。

Cargo.toml の dev opt-level=1 と drive のゼロ分岐を本人が反映。cargo build --locked --offline 成功、未使用警告2件。ELF の LOAD 領域を PowerShell と Python で照合。FLASH 41,840 B、静的 RAM 472 B（data 24、bss 448）。スタック最大使用量と実機動作は未確認。

### 最適化設定前の記録

src/main.rs で stop が set_power(0.0) を呼ぶ。drive は負なら backward(power.abs())、ゼロは forward(0.0) となるので stop に分ける。cargo build --locked --offline は rust-lld で FLASH 16,000 B 超過。cargo build --locked --offline --config 'profile.dev.opt-level=1' 成功。ELF の FLASH 使用範囲は 41,840 / 131,072 B。未使用警告2件。Cargo.toml は未変更。実機書き込みなし。

基板シルクに準拠。2回の実測で未押下4064～4070、SW1 3483～3488、SW2 3190～3193、両押し2820～2824。C版と単押し名称が逆。TxBuf は128バイトで表示最大36バイト。

## 次にすること

1. [学習計画](learning-plan.md) と [main.rs](../src/main.rs) を照合する。共有確認だけなら現在地、前回の測定値、次の作業を答えて終了する。
2. G431 とドライバの制御ピンは直結と本人確認。公式メイン基板 Rev.1.0 の U2 DRV8835 は MODE が 3.3 V（実機未実測）。TI 表4で PHASE/ENABLE モードの ENABLE Low はブレーキ。公式図の Nucleo は F303K8 なので G431 は D0/D12/D10/D11 とピン表で照合。

3. src/main.rs は SW1 で右輪を駆動する状態。実習1はビルドのみ。UART 受信実習前に駆動処理を切り離す。

## Step 2-9a 実習2 前進・後進の共通化

src/main.rs の forward は High、backward は Low。両方から set_power を呼び、clamp と四捨五入を共通化。cargo build --locked --offline 成功、dir と未使用メソッドの警告2件。stop は直接 0% を指定中。次は self.set_power(0.0) に統一し、有限入力で正は forward、負は大きさを backward、ゼロは stop に振り分ける drive を定義。ビルドのみ。新メソッドは実機未確認。

本人希望は set_power の隠蔽、forward/backward 維持、符号付き入力対応。まず同一モジュールで機能を作る。drive は符号で方向別メソッドと stop に振り分ける。非有限値、反転処理、C 版の不感帯の採否は未確定。

実機の DRV8835 は MODE が 3.3 V 固定で空き端子なし。ブレーキ中も手回し可能と本人確認。ブレーキを優先して stop は Duty 0% を維持。coast は実装せず、将来のタイヤ手回しによる機能選択もブレーキ状態で行う。

延期した問7。motor.rs の pub struct LeftMotor の dir と pwm が非公開の場合、Q7-1 main.rs で LeftMotor { dir: motor_l_dir, pwm: motor_l_pwm } を構築できるか。Q7-2 非公開のまま生成する方法は何か。

補足問題（未回答）。Q6-1 left.stop() 内の self.set_power(0.0) で self は何を指すか。Q6-2 set_power(&mut self, power: f32) を呼ぶ forward の引数を &self に変更できるか、理由は何か。

## Step 2-9a 実習2 前進と後進の共通化（未実施）

src/main.rs の forward は clamp 後に (power * max_duty as f32 + 0.5) as u32 で四捨五入。cargo build --locked --offline 成功、dir と forward の未使用警告2件。呼び出しなし。次は停止状態からの左単輪を前提に、方向設定以外を set_power(&mut self, power: f32) に移し、forward と backward から呼ぶ。定義とビルドのみ。非有限値と駆動中の反転は未対応。

## Step 2-9a 実習2 問5（回答済み）

Q5-1 clamp は正解。ch はチャンネルで、乗算には max_duty as f32 を使う。Q5-2 名称は正解。シャドーイングは同名の新しい束縛、再代入は既存の可変変数の更新と補足。Q5-3 は A。制御演算で想定した有限の上限超過は飽和させる。非有限値の方針は未決定。src/main.rs はまだ u8 版でビルド成功、dir と forward の警告2件。次は定義のみ変更。10% は 0.1。実機書き込みなし。

## Step 2-9a 実習2 問4（回答済み）

Q4-1 は f32 × u32 で E0277。乗算前に max_duty as f32 が必要。Q4-2 の1062は正解。Q4-3 は直接 CCR に書いた場合の100%を正しく予想。Embassy では10200は上限8500を超え、書き込み前の assert で panic。最小例で計算を確認。src/main.rs は未変更、実機未確認。次は DIR 操作前に入力を検証する方法を検討。

## Step 2-9a 実習2 問3（回答済み）

src/main.rs で forward(&mut self, duty: u8) が左 DIR High と百分率設定を実行する定義を確認。cargo build --locked --offline 成功、dir と forward の未使用警告2件。呼び出し・実機確認なし。Embassy 0.6.0 は整数百分率を分母100で換算し、100超は assert。170 MHz、20 kHz の設定から PSC=0、ARR=8499、max_duty_cycle()=8500 と計算（未実測）。比較値直接指定と分数指定を紹介。単位変更は未実施。

既存の impl 内で左前進メソッドの空欄を埋める。停止中から開始、duty は 0～100 の u8。定義のみで呼び出し・実機書き込みなし。

```rust
fn forward(___, duty: ___) {
    self.dir.___();
    self.pwm.ch1().set_duty_cycle_percent(___);
}
```

## Step 2-9a 実習2 問2（回答済み）

Q2-1 は mut self と Duty 0、Q2-2 の left.stop() は正解。Q2-3 は &mut self が使える点は正解。mut self でも内部の ch1() は呼べると説明。左 DIR の初期 High は削除済み。cargo build --locked --offline で src/main.rs:145 の呼び出しが left を移動し、158行目で E0382。最小例で &mut self の成功を確認。本人が66行目を直した後のプロジェクトビルドは未確認。実機書き込み不要。

## Step 2-9a 実習1

Q1-1 は &'d bool、&'d u16 と回答。値への参照とライフタイム引数を持つドライバ型の違いを説明。Q1-2 のフィールド初期化と Q1-3 のムーブ後の再使用不可は型修正を前提に正解。

LeftMotor<'d> に Output<'d> と SimplePwm<'d, TIM16> を移し、左の Duty 0% と enable は left.pwm.ch1() 経由。右側は変更なし。cargo build --locked --offline 成功、警告なし。追加の left.dir.set_high() は PA10 を Low から High に変えるため、前進時まで移すよう提案。修正後のビルドと実機確認は未実施。次は impl と &mut self。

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
