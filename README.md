# bitburner-remote-api-tool

[Bitburner](https://github.com/bitburner-official/bitburner-src) の Remote API を使って、ローカルのディレクトリと Bitburner の `home` サーバーのファイルを同期するツールです。

Bitburner がこのツールに WebSocket で接続し、このツールはその接続を通じてファイルの取得・書き込み・削除を行います。

## インストール

```console
$ cargo install --path .
```

## 使い方

### 1. ツールを起動する

同期したいディレクトリとポートを指定して起動します。

```console
$ bitburner-remote-api-tool --dir ./scripts --port 12525
```

起動するとターミナル全体が次のような画面になります。上の枠にログ、最下行に Bitburner との接続状態と操作できるキーが表示されます。

```text
┌logs──────────────────────────────────────────────────────────────────────────────────────┐
│2026-12-20T12:00:00.000000Z  INFO bitburner_remote_api_tool: watching "/path/to/scripts"  │
│2026-12-20T12:00:00.000000Z  INFO bitburner_remote_api_tool: auto-push: off               │
│2026-12-20T12:00:00.000000Z  INFO bitburner_remote_api_tool: listening on 127.0.0.1:12525 │
│                                                                                          │
└──────────────────────────────────────────────────────────────────────────────────────────┘
disconnected  a: auto-push (off)  d: download  u: upload  q: quit
```

ログは新しいものから、枠に入る分だけ表示します。ツールが保持するログは最新の 1000 行までです。

`--port` を省略すると OS が空いているポートを割り当てるため、起動するたびに番号が変わります。Bitburner 側の設定を変えずに済むよう、固定のポートを指定するのがおすすめです。

### 2. Bitburner から接続する

Bitburner の Options にある Remote API の設定で、hostname に `127.0.0.1`(または `localhost`)、port にツールが表示したポート番号を入力して接続します。

最下行の先頭は、接続している間は `connected`、切断されると `disconnected` になります。

接続すると、ツールはローカルと Bitburner のファイルの差分をログに表示します。この時点では、どちらのファイルも変更しません。

```text
... INFO bitburner_remote_api_tool: "b.js" (local != remote)
... INFO bitburner_remote_api_tool: "c.js" (remote none)
... INFO bitburner_remote_api_tool: (local none) "d.js"
```

| 表示 | 意味 |
| --- | --- |
| `"b.js" (local != remote)` | 両方にあるが、内容が異なる |
| `"c.js" (remote none)` | ローカルにだけある |
| `(local none) "d.js"` | Bitburner にだけある |

### 3. キーで同期する

| キー | 動作 |
| --- | --- |
| `u` | upload: ローカルにだけあるファイルと内容が異なるファイルを、Bitburner に書き込む |
| `d` | download: Bitburner にだけあるファイルと内容が異なるファイルを、ローカルに書き込む |
| `a` | auto-push(下記)の ON / OFF を切り替える。今の状態は最下行に表示される |
| `q` または Ctrl+C | 終了する |

upload と download はファイルを削除しません。書き込み先にだけあるファイルはそのまま残ります。内容が異なるファイルは、確認なしで上書きします。

### auto-push

auto-push が ON の間は、ローカルのファイルの変更を監視し、そのたびに Bitburner へ反映します。

- ファイルを作成・変更すると、その内容を Bitburner に書き込みます。
- ファイルを削除すると、Bitburner のファイルも削除します。
- ファイルの名前を変更すると、元の名前のファイルを削除し、新しい名前で書き込みます。ただし OS によっては、名前の変更を検知できないことがあります。
- OFF の間に行った変更は、後から ON にしても反映しません。ON にしたときに差分を表示するので、必要なら upload(`u`)で反映してください。

auto-push は起動時には OFF です。起動時から ON にするには `--auto-push` を指定します。

## 同期の対象

- Bitburner 側は `home` サーバーのファイルだけを対象とします。
- ローカル側は `--dir` で指定したディレクトリ以下のファイルを、サブディレクトリも含めて対象とします。`sub/a.js` は Bitburner の `sub/a.js` に対応します。
- 対象とする拡張子は、Bitburner が受け付ける `.js` `.jsx` `.ts` `.tsx` `.script` `.txt` `.json` `.css` です。それ以外のファイルは無視します。
- download では、`../a.js` や `/a.js` のように `--dir` の外を指すファイル名は書き込みません。

## オプション

| オプション | 説明 | 既定値 |
| --- | --- | --- |
| `--dir <DIR>` | 監視・同期するディレクトリ | `.` |
| `--port <PORT>` | 待ち受けるポート。`0` のときは OS が割り当てる。環境変数 `PORT` でも指定できる | `0` |
| `--host <HOST>` | 待ち受けるアドレス。ほかのホストから接続を受け付けるには `0.0.0.0` を指定する | `127.0.0.1` |
| `--auto-push` | 起動時から auto-push を ON にする | OFF |

## 注意

- 画面を描くため、ターミナルの中で起動してください。端末のない環境ではエラーで終了します。出力をファイルにリダイレクトすると、画面の制御文字がそのまま書き込まれます。
- 同時に接続できる Bitburner は 1 つだけです。新しい接続があると、以降の操作はその接続に対して行います。
- download で書き込んだファイルも監視の対象になるため、auto-push が ON だと同じ内容を Bitburner に書き込み直します。内容は同じなので害はありません。
