
# Rust HTTP Server Benchmark

English version: [README.md](README.md)

Rust 製 HTTP サーバー実装の簡易ベンチマーク結果です。  
`GET /hello` に対して `hello` を返すだけの最小構成で比較しました。  
これらの計測は数十回行い、外れ値でないことを確認できています。  
またこれ以下の文章は測定結果をLLMに分析させたものです。  

比較対象:

- actix-web
- axum
- hyper
- kurosabi

---

## ベンチマーク環境

- OS: Windows 11
- CPU: Intel Core i9-11900K
- Memory: 47GB DDR4-2800
- ベンチマーク時は、停止可能なプロセスを可能な限り停止した状態で測定
- 各測定は **2回連続で実行し、後に実行した結果を採用**

---

## ベンチマーク対象

すべて `GET /hello` に対して `hello` を返すだけの実装です。

---

## 使用ツール

負荷試験には `oha` を使用しました。

実行コマンド:

```powershell
.\oha-windows-amd64.exe -z 10s -c 200 http://127.0.0.1:3000/hello # actix
.\oha-windows-amd64.exe -z 10s -c 200 http://127.0.0.1:3001/hello # axum
.\oha-windows-amd64.exe -z 10s -c 200 http://127.0.0.1:3002/hello # hyper
.\oha-windows-amd64.exe -z 10s -c 200 http://127.0.0.1:3003/hello # kurosabi
````

条件:

* Duration: 10s
* Concurrency: 200
* Endpoint: `/hello`
* Response body: `hello`

---

## 指標について

* **Requests/sec**: 1秒あたりに処理できたリクエスト数
* **Average**: 平均レスポンスタイム
* **p50**: 50% のリクエストがこの時間以下
* **p95**: 95% のリクエストがこの時間以下
* **p99**: 99% のリクエストがこの時間以下
* **p99.9**: 99.9% のリクエストがこの時間以下
* **Max**: 最も遅かったリクエスト時間

---

## 結果まとめ

| Server   | Requests/sec | Avg (ms) | p50 (ms) | p95 (ms) | p99 (ms) | p99.9 (ms) | Max (ms) |
| -------- | -----------: | -------: | -------: | -------: | -------: | ---------: | -------: |
| actix    |  46,623.4473 |   4.2790 |   4.1203 |   7.3056 |   8.9347 |    11.1651 |  17.6294 |
| axum     |  48,763.3611 |   4.0946 |   3.9687 |   6.4912 |   7.8943 |    10.2854 | 523.0516 |
| hyper    |  53,822.6072 |   3.7096 |   3.5986 |   5.8070 |   6.9984 |     8.9679 |  23.5547 |
| kurosabi |  55,413.6738 |   3.6022 |   3.4850 |   5.7590 |   7.0424 |     9.2435 |  29.0852 |

---

## メモリ使用量

アイドル時と負荷時のメモリ使用量です。

| Server   |  Idle | Under Load |
| -------- | ----: | ---------: |
| actix    | 6.4MB |      7.8MB |
| axum     | 4.6MB |      8.0MB |
| hyper    | 3.7MB |      5.8MB |
| kurosabi | 2.7MB |      5.2MB |

---

## 所感

### スループット

![スループット比較](images/oha_throughput_comparison.png)

今回の条件では `kurosabi` が最も高いスループットを示しました。

順位は以下の通りです。

1. kurosabi — 55.4k req/s
2. hyper — 53.8k req/s
3. axum — 48.8k req/s
4. actix — 46.6k req/s



`hyper` と `kurosabi` がかなり高く、`hello world` のような極小エンドポイントでは低オーバーヘッドな実装が強く出ています。

### レイテンシ

![レイテンシ比較](images/oha_latency_grouped_log.png)

平均・p50・p95・p99 のいずれでも、概ね `kurosabi` と `hyper` が優位でした。

* `kurosabi` は全体的にバランスが良い
* `hyper` も非常に近い性能
* `axum` は平均・分位点は悪くないが、最大遅延に大きな外れ値がある
* `actix` は今回の条件ではやや控えめ

特に `axum` は `Max = 523ms` という大きな外れ値が1件あり、通常時の分布とは別にテールで大きく崩れるケースが観測されました。
ただし `p95` や `p99` 自体は比較的良好なので、全体が遅いというより一部の極端な遅延が最大値に現れたと見るのが妥当です。

### メモリ

メモリ使用量は `kurosabi` が最も小さく、次に `hyper`、`axum`、`actix` の順でした。

アイドル時・負荷時ともに `kurosabi` と `hyper` がかなり軽量です。

---

## 注意点

この結果は以下の条件に強く依存します。

* 単純な `hello world` エンドポイントであること
* Windows 11 上での測定であること
* ローカルループバック通信であること
* `oha -z 10s -c 200` という条件であること
* 実アプリケーションのような JSON シリアライズ、DB アクセス、認証、ミドルウェア等を含まないこと

そのため、この結果はあくまで **最小構成における HTTP 処理オーバーヘッドの比較** として見るべきです。

---

## 結論

今回の簡易ベンチマークでは、

* **最高スループット**: kurosabi
* **次点**: hyper
* **メモリ効率も最良**: kurosabi
* **既存フレームワーク勢では hyper が最も軽量**
* **axum は普段の分布は悪くないが、最大遅延に外れ値あり**
* **actix は安定しているが、今回の条件ではスループット・レイテンシともにやや不利**

という結果になりました。

`hello world` のような最小ケースでは、実装の薄さとランタイム上のオーバーヘッド差が比較的そのまま出やすいことが分かります。

---

## Raw Notes

### actix

* Requests/sec: 46623.4473
* Avg: 4.2790 ms
* p50: 4.1203 ms
* p95: 7.3056 ms
* p99: 8.9347 ms
* p99.9: 11.1651 ms
* Max: 17.6294 ms
* Memory: 6.4MB idle / 7.8MB load

### axum

* Requests/sec: 48763.3611
* Avg: 4.0946 ms
* p50: 3.9687 ms
* p95: 6.4912 ms
* p99: 7.8943 ms
* p99.9: 10.2854 ms
* Max: 523.0516 ms
* Memory: 4.6MB idle / 8.0MB load

### hyper

* Requests/sec: 53822.6072
* Avg: 3.7096 ms
* p50: 3.5986 ms
* p95: 5.8070 ms
* p99: 6.9984 ms
* p99.9: 8.9679 ms
* Max: 23.5547 ms
* Memory: 3.7MB idle / 5.8MB load

### kurosabi

* Requests/sec: 55413.6738
* Avg: 3.6022 ms
* p50: 3.4850 ms
* p95: 5.7590 ms
* p99: 7.0424 ms
* p99.9: 9.2435 ms
* Max: 29.0852 ms
* Memory: 2.7MB idle / 5.2MB load
```