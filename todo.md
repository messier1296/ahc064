# DP 完成 TODO

## 目的

`select_next_turn_action` を、「1 ターンで同時に実行するアクション集合」を選ぶ関数として完成させる。

選ばれるアクション集合は、問題文の制約を満たす必要がある。

- 1 ターン内で同じ出発線を 2 回以上使わない。
- 1 ターン内で同じ一時線を 2 回以上使わない。
- 出発線の index が増えるなら、一時線の index も増える。
- 各移動は、移動元の車両数と移動先の容量制約を満たす。

非交差条件は「出発線と一時線の単調なマッチング」として表せるので、現在の `dp[i][j]` 方向性はこの問題に合っている。

## 目標の関数形

`select_next_turn_action` は、何も返さない関数ではなく、純粋にアクションを選ぶ関数にする。

```rust
fn select_next_turn_action(&self) -> Vec<Action>
```

この関数の中では `State` を変更しない。アクション選択と状態更新は分ける。

状態更新は後で別関数として追加する。

```rust
fn apply_actions(&mut self, actions: &[Action])
```

こうしておくと、バグが「アクション選択」にあるのか「状態更新」にあるのかを切り分けやすい。

## DP の定義

次のように定義する。

```text
dp[i][j]
```

意味:

```text
出発線 0..i と一時線 0..j までを見たとき、
非交差条件を満たすアクション集合で得られる評価差分の最大値。
```

ここで `i` と `j` は「最後に使った index」ではなく、「見終わった prefix の長さ」として扱う。

初期状態:

```rust
dp[0][0].score = 0;
```

この DP では、1 ターン内の合計 `diff` だけを最大化すればよい。`self.evaluate()` は全候補に共通する定数なので、DP の初期値に足す必要はない。

## Node の初期化

現在の `Node::new()` は `score = 0` になっている。これは未到達セルも到達済み扱いになってしまうため、DP として危険。

負の無限大を表す定数を追加する。

```rust
const NEG_INF: i16 = -1 << 14;
```

`Node::new()` は次のようにする。

```rust
impl Node {
    fn new() -> Self {
        Self {
            score: NEG_INF,
            prev: None,
        }
    }
}
```

固定長配列で初期化できるように、`Node` は `Copy` にする。

```rust
#[derive(Clone, Copy)]
struct Node {
    score: i16,
    prev: Option<Prev>,
}
```

`Prev` はすでに `Copy` なので、この変更は可能。

## DP の保持方法

この問題では `R = 10` 固定なので、ヒープ確保する必要は薄い。

```rust
let mut dp = [[Node::new(); LINE_NUMBER + 1]; LINE_NUMBER + 1];
```

`Vec<Vec<Node>>` より、この固定長配列の方が単純で速い。

`11 x 11` の配列初期化コストは十分小さい。`State` に DP バッファを持たせて再利用するのは、実測してここがボトルネックだと分かってからでよい。

## 遷移

各状態 `(i, j)` から、3 種類の遷移を行う。

### 出発線を使わない

このターンで出発線 `i` を使わない。

```rust
(i, j) -> (i + 1, j)
```

差分:

```rust
0
```

アクション:

```rust
None
```

### 一時線を使わない

このターンで一時線 `j` を使わない。

```rust
(i, j) -> (i, j + 1)
```

差分:

```rust
0
```

アクション:

```rust
None
```

### 組 `(i, j)` を使う

出発線 `i` と一時線 `j` の間で 1 つのアクションを選び、両方進める。

```rust
(i, j) -> (i + 1, j + 1)
```

両方向を試す。

出発線から一時線へ:

```rust
Action::ToTemporary(i, j, k)
```

一時線から出発線へ:

```rust
Action::ToDeparture(j, i, k)
```

重要: 現在の `Action::ToDeparture(from, to, len)` は次の意味になっている。

```text
from = 一時線の index
to   = 出発線の index
```

そのため、DP ループでは `(i, j, k)` ではなく `(j, i, k)` を渡す。

各候補アクションについて、次のように評価する。

```rust
if let Ok(diff) = self.eval_action(action) {
    relax(&mut dp, (i, j), (i + 1, j + 1), diff, Some(action));
}
```

## ループ範囲

prefix DP なので、ループは `0..=LINE_NUMBER` で回す。

ただし、`self.departure[i]` や `self.temporary[j]` にアクセスするのは、index が範囲内のときだけにする。

```rust
if i < LINE_NUMBER {
    relax(... (i + 1, j) ...);
}

if j < LINE_NUMBER {
    relax(... (i, j + 1) ...);
}

if i < LINE_NUMBER && j < LINE_NUMBER {
    // アクション候補を試す
}
```

これで `i == 10` や `j == 10` のときに誤って配列アクセスすることを避けられる。

## relax 関数

到達不能な状態からの遷移は無視する。

```rust
if dp[from.0][from.1].score == NEG_INF {
    return;
}
```

その上で通常の更新を行う。

```rust
let new_score = dp[from.0][from.1].score + diff;
```

同点の場合は、まずは単純に更新しない方針でよい。

```rust
if new_score > dp[ni][nj].score
```

タイブレークは後で調整する。

将来的なタイブレーク候補:

- アクション数が多い方を優先する。
- `k` が大きい方を優先する。
- 出発線を再構築したい段階では `ToDeparture` を優先する。

まずは基本 DP の正しさを優先し、タイブレークは後回しにする。

## アクション復元

DP を埋めたあと、次の位置から復元する。

```rust
let mut i = LINE_NUMBER;
let mut j = LINE_NUMBER;
```

`prev` をたどって戻る。

```rust
let mut actions = vec![];

while i > 0 || j > 0 {
    let prev = dp[i][j].prev.expect("reachable final DP state");
    if let Some(action) = prev.action {
        actions.push(action);
    }
    i = prev.pi;
    j = prev.pj;
}

actions.reverse();
actions
```

`reverse()` 後のアクション列は、出発線 index と一時線 index がともに増加する順になる。そのため、1 ターンの同時実行として有効な順序になる。

## 空アクションの扱い

全てのアクションの `diff` が 0 以下の場合、DP は空のアクション集合を返すことがある。

これは selector としては許容する。

```rust
Vec::new()
```

呼び出し側で次の方針を決める。

- 有効な手がないなら停止する。
- fallback heuristic に切り替える。
- 局所解から抜けるために 0 点差分の手も許可する。

出力形式では `K_t >= 1` が必要だが、`select_next_turn_action` が無理に適当な手を返すべきではない。出力側が、空でないターンだけを出力する。

## 差分を足し合わせてよい理由

1 ターン内では、同じ出発線や同じ一時線を 2 回以上使えない。

したがって、選ばれたアクション同士は互いに異なる出発線・一時線を触る。`eval_action` が評価している局所的な境界変化は、同じターン内の他のアクションと干渉しない。

そのため、各アクションの `eval_action` の結果を単純に足し合わせてよい。

## 状態更新は後で作る

selector が動いたら、次に状態更新関数を実装する。

```rust
fn apply_actions(&mut self, actions: &[Action])
```

この関数では次を更新する。

- `departure`
- `temporary`
- `is_next_train`
- `is_top_place`

おすすめの実装方針:

1. 各移動で影響を受ける出発線・一時線について、移動前の局所評価を記録する。
2. 全ての移動を適用する。
3. 移動後の局所評価を再計算する。

ただし最初は、全ての `is_next_train` と `is_top_place` を毎回ゼロから再計算する方がよい。車両は 100 個しかないので、微小な高速化より正しさを優先する。

## 検証チェックリスト

DP 実装後に確認すること:

- `cargo fmt` を実行する。
- `cargo check` を実行する。
- 一時的な debug assertion で、返された 1 ターンが次を満たすことを確認する。
- 同じ出発線 index が重複していない。
- 同じ一時線 index が重複していない。
- ペアが出発線 index・一時線 index の両方で狭義単調増加している。
- 容量超過や大きすぎる `k` に対して `eval_action(action)` が `Err(())` を返す。
- `select_next_turn_action` が合法アクションだけを返す。

## 推奨実装順

1. `NEG_INF` を追加する。
2. `Node` を `#[derive(Clone, Copy)]` にする。
3. `Node::new()` を `NEG_INF` 初期化に変える。
4. `select_next_turn_action(&self) -> Vec<Action>` に変える。
5. `Vec<Vec<Node>>` を固定長配列 DP に変える。
6. `dp[0][0].score = 0` にする。
7. skip 遷移と pair 遷移に範囲チェックを入れる。
8. `ToTemporary(i, j, k)` と `ToDeparture(j, i, k)` の両方を試す。
9. `dp[LINE_NUMBER][LINE_NUMBER]` からアクションを復元する。
10. `Vec<Action>` を返す。
11. `cargo fmt` を実行する。
12. `cargo check` を実行する。
13. `apply_actions` を別関数として実装する。

