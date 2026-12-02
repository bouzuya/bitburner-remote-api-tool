# AGENTS.md

## コーディング規約

### 分岐には `match` を使う

- 値による分岐には常に `match` を使う。`if let` / `let else` は使わない。
- `match` では、enum の variant を `_` でまとめず、すべて列挙する。
- 何もしない腕も省略せず、`// do nothing` コメント付きで明示する。

```rust
match to_sync_target_filename(path) {
    None => {
        // do nothing
    }
    Some(filename) => ops.push(Op::Delete(filename)),
}
```

理由:

- `if let` / `let else` は実質的に `_` を含む `match` であり、網羅性検査が効かない。
  enum に variant が追加されても、コンパイラが未処理の箇所を検出できない。
- `Option` であっても、`if let Some(Op::Push(..))` のように中のパターンを絞り込んだ時点で
  `Some` の他の値まで黙って無視される。この変更は小さな差分に見えるが、コンパイラも Clippy も警告しない。
- 分岐の書き方が 1 つに揃うことで、読むときに考えるパターンが減る。

### 例外

- `?` 演算子や `Option` / `Result` の `map` / `and_then` などによる値の変換は使ってよい。
- `while let` は使ってよい。分岐というより、繰り返しとその終了条件を表すものとして扱う。
  ただしパターンは `Some(x)` のように終了判定だけにとどめ、中身の分岐はループ内の `match` で行う。
  `while let Some(Ok(x))` のように絞り込むと、パターンに合わない値で黙ってループが終わるため使わない。

```rust
while let Some(message_result) = stream.next().await {
    match message_result {
        Err(e) => { /* ... */ }
        Ok(message) => { /* ... */ }
    }
}
```

`while let Some(x)` を許し、`if let Some(x)` を許さない理由:

- 網羅性の点では両者は同じで、中のパターンが束縛だけなら `Some` 側の取りこぼしはない。
  違いは「マッチしなかったときの意味が決まっているか」にある。
- `while let Some(x)` の `None` は常に「繰り返しの終わり」を意味し、動作も「ループを抜けて次へ進む」に固定されている。
  終了後の処理はループの後に書く場所が構造として存在する。`None` の扱いについて判断の余地がなく、判断し忘れることもない。
  `for` (`Iterator::next` が `None` になるまで繰り返す) と同じ性質であり、`while let` は async ストリームのように `for` を使えない場面での代替と考えられる。
- `if let Some(x)` の `None` の意味は場面ごとに異なる (対象外なのでスキップ / 値がない / 起こりえない異常)。
  `else` を書かないと「何もしない」が暗黙に選ばれ、それが正しい判断か考慮漏れかをコードから区別できない。
  `None => { // do nothing }` と書くことで、判断したことをコードに残す。
- 誤りの現れ方も異なる。`while let` で終了判定を誤るとループが早く終わり、処理が止まるため気づきやすい。
  `if let` で `None` の扱いを誤ると、何も起きずに処理が進むため表に出にくい。
- `if let Some(x)` を条件付きで許すと、`Some(x)` から `Some(Op::Push(..))` への書き換えで簡単に条件が崩れる。
  `while let` の条件はループ終了という目に見える構造に結びついているが、`if let` にはそれがない。
