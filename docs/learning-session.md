# 学習の引き継ぎ

2026-12-26 更新。Step 1-3（`2440f29`）まで完了。次は **Step 2-1　USART2 で文字列を送信**。未着手。

## 次にすること

1. [学習計画](learning-plan.md) と [main.rs](../src/main.rs) を照合する。共有確認だけなら現在地、前回の測定値、次の作業を答えて終了する。
2. 学習再開時は C 版の `reference_project/Core/Src/usart.c` と `reference_project/santamaria.ioc` を確認する。改造機の PA2（USART2_TX）から PC までの接続経路は未確認。接続方法を決めつけない。
3. C 版の 115200 bps、8N1、フロー制御なしを基準に、起動時に端末へ `Hello, Rust!` を送る。まず送信のみ。バイト列・スライス・Result を説明し、本人が実装する。

## 設問と理解度

- 未回答の設問・途中の課題なし。Phase 1 完了。
- 可変借用で LED 操作を関数化し、所有権の移動と借用を比較した。非同期関数、Future、ライフタイム、Default、Option を学習済み。UART 送信時にバッファの借用を復習する。

## コードと検証

- `src/main.rs` は HSI 16 MHz ÷ 4 × 85 ÷ 2、PLL1_R、BOOST 有効。設定上の SYSCLK は 170 MHz。周波数自体は未実測。
- 前回の `cargo build --locked --offline` は成功。PB8 実測は 2.00 Hz、周期 500.0 ms、Duty 24.80%。クロック変更前後で一致。
- USART2 の Rust 実装と端末表示は未確認。PC ごとに接続先を確認する。
