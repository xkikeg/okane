# okane オカネ

[![CircleCI](https://circleci.com/gh/xkikeg/okane/tree/main.svg?style=svg)](https://circleci.com/gh/xkikeg/okane/tree/main)
[![crates.io](https://img.shields.io/crates/v/okane?style=flat-square)](https://crates.io/crates/okane)

okane （オカネ）は [ledger-cli][ledger official] のフォーマットに準拠したプレーンテキスト帳簿アプリケーションです。

現在ツールが実装しているコマンドは下記のとおりです。
* `balance`: 各アカウント(口座)の残高を表示します。
* `register`: 指定口座の変動を表示します。仕訳帳に相当します。
* `ui`: 残高と仕訳帳をターミナルUI上で対話的に表示します。
* `accounts`: アカウント(口座)の一覧を表示します。
* `tags`: ファイル中のタグの一覧を表示します。
* `format`: Ledgerファイルのフォーマッターです。
* `import`: 色々なデータファイル (CSV, ISO Camt053 XML)をLedgerフォーマットに取り込みます。
* `primitive`: まだまともに使えるかよくわからないサブコマンドがまとめられています。

## 使用方法

注意: まだ開発中なので突然引数などが変わることがあります。

またサポートされている文法は[syntax](doc/syntax.md)のとおりです。

### インストール

バージョン0.19.0以降はバイナリのリリースがあるので`cargo binstall`が使えます。

```shell
$ cargo binstall okane
```

もしソースからコンパイルしたければ`cargo install`してください。

```shell
$ cargo install okane
```

### 各種クエリ

[ledger-cli][ledger document]同様のコマンドです。オプションの詳細は `--help` を見てください。

```shell
$ okane accounts -f /path/to/file.ledger
$ okane tags -f /path/to/file.ledger [--values]
$ okane balance -f /path/to/file.ledger [optional account]
$ okane register -f /path/to/file.ledger [optional account]
```

### 対話的なTUI

`okane ui` は残高レポートをターミナルUIで開きます。
コマンドを何度も実行することなく色んな情報を確認できます。

```shell
$ okane ui -f /path/to/file.ledger
```

[![okane ui のデモ](https://asciinema.org/a/tqcqRCXYuTNYGmC5.svg)](https://asciinema.org/a/tqcqRCXYuTNYGmC5)

最初の画面はフラットなアカウントごとの残高リストです。`t` でアカウントの親子関係を考慮したツリー表示に切り替わり、`space` で選択中のサブツリーを、`x` で全体を折りたたみます。`/`, `C-s`, `C-r` でアカウント名を検索でき (それぞれ Vim 風、Emacs 風になっています)、`Enter` で選択したアカウントの仕訳帳を開きます。仕訳帳でも同じキーで摘要と日付を検索できます (例えば `/2024-03` で3月に移動します)。`r` でファイルを読み込み直すので、UIを開いたままファイルを編集できます。終了は `q` です。`?` で各種操作を確認できます。

`--migemo-dict` に [cmigemo](https://www.kaoriya.net/software/cmigemo/) の辞書を渡すと、日本語のアカウント名や摘要をローマ字で検索できます。入力した文字列は正規表現に展開されるので、`ginkou` で `資産:銀行` が見つかります。展開は [migemo](https://crates.io/crates/migemo) クレートで行うため、cmigemo 本体はいりません。

```shell
$ okane ui --migemo-dict /usr/share/cmigemo/utf-8/migemo-dict -f /path/to/file.ledger
```

検索バーでは `M-m` でローマ字検索と通常の正規表現検索を切り替えられます (migemo は正規表現の記号をエスケープするため)。今どちらなのかはプロンプトに `[migemo] /`、`[regex] /` のように表示されます。`--migemo=false` を付けると正規表現検索で始まります。辞書は読み込み時に検査され、壊れていればエラーになります。cmigemo と同じように修復して読むには `--migemo-strict=false` を指定します。辞書のパスは設定ファイルの `[ui]` に `migemo-dict = "..."` と書いておくこともできます。

`balance` や `register` と同じ評価用オプションが使えるので、通貨換算や日付指定も可能です。

```shell
$ okane ui --price-db ~/ledger/prices.db -X CHF -f /path/to/file.ledger
$ okane ui --price-db ~/ledger/prices.db -X CHF --historical -f /path/to/file.ledger
$ okane ui --start 2024-01-01 --end 2025-01-01 -f /path/to/file.ledger
```

オプションは `.` で開くダイアログからも変更できます。換算先の通貨、日付範囲、価格DBを書き換えるとレポートが再計算され、選択位置などの状態はそのまま保たれます。現在有効なオプションはステータスバーに表示されます。

金額は Ledger ファイルで各通貨に宣言した書式で表示されます。例えば `commodity CHF` に `format 1,000.00 CHF` とあれば `1,234.50 CHF` と表示されます。
`--amount-format=comma3dot` や `--amount-format=plain` を指定すると全ての通貨をその書式で表示し、フォームからも切り替えられます。
既定にするには設定ファイルの `[ui]` に `amount-format` を書きます (後述)。
これは UI だけの話で、`balance` や `register` はスクリプトから読みやすいよう常に区切りのない数値を出力します。

### 設定ファイル

毎回指定するオプションはTOMLの設定ファイルに書いておくこともできます。okane はまずユーザー設定
`$XDG_CONFIG_HOME/okane/config.toml` (`$XDG_CONFIG_HOME` が未設定なら `~/.config/okane/config.toml`、Windows では
`%APPDATA%\okane\config.toml`) を読み、次にカレントディレクトリから親をたどってホームディレクトリまでで最も近い
`okane.toml` を読みます。`okane.toml` の値はユーザー設定より、コマンドラインのオプションはその両方より優先されます。

```toml
# -f / --file を指定しなかった時の Ledger ファイル
source = "main.ledger"

[report]                  # balance, register, ui で共通
price-db = "prices.db"
exchange = "CHF"          # -X / --exchange
account-filter = "regex"  # "regex" または "exact"

[register]                # register でだけ [report] を上書き
conversion = "historical" # "historical" または "up-to-date"
sort = "date"

[ui]
conversion = "up-to-date"
migemo-dict = "/usr/share/cmigemo/utf-8/migemo-dict"
amount-format = "comma3dot" # "ledger"、"comma3dot" または "plain"

[import]
rules = "import.yml"      # -r / --rules
ledger = "main.ledger"    # --interactive の --ledger、省略時は source
```

キーはオプションの長い名前 (`-X` ではなく `--exchange` の方) から `--` を除いたものです。相対パスはそれを書いた設定ファイルからの相対パスで、`~/` はホームディレクトリを指します。
存在しないキーを指定した場合はエラーになります。なお `--historical` と `--up-to-date` はそれぞれ `--conversion=historical`、`--conversion=up-to-date` の短縮形です。

`OKANE_CONFIG=path/to/file.toml` を指定するとそのファイルだけを読み、`OKANE_CONFIG=""` または `okane --no-config <command>` はどの設定ファイルも読みません。

Ledger ファイルは `-f` / `--file` か `source` で指定するので、`balance` と `register` の引数はすべてアカウントのパターンになります。
どちらも無い場合に限り最初の引数をファイルとして扱いますが、この書き方は廃止予定なので使わないでください ([#653](https://github.com/xkikeg/okane/issues/653))。

### format

```shell
$ okane format ~/ledger/account.ledger
```

現在は整形済みのテキストを標準出力に吐くだけになっています。近々inplaceの置換やdiffモード、recursiveオプションを実装したいと思っています。

### CSV / ISO Camt053 XMLファイルの取り込み

`import` コマンドでは各種取引明細ファイルからLedgerフォーマットに取り込むことができます。摘要欄などに正規表現でマッチして仕訳できるようになっています。

まず最初にYAML形式の設定ファイルを用意します。このファイルに取り込み時の設定を書きます。この例ではファイルが `~/ledger` に保存されていると仮定します。
フォーマットは[import](doc/import.ja.md)に解説があります。実例は `testdata/import/` 以下のyamlを参考にしてください。

その状態でまずは `okane import` コマンドを実行してください。読み込まれたLedgerフォーマットのデータは標準出力に吐かれるので、まず `/dev/null` にリダイレクトすると設定のエラーを確認できます。

```shell
$ RUST_LOG=info okane import --rules ~/ledger/import.yml ~/ledger/input_file.csv > /dev/null
```

ログを読んである程度満足するまで設定ファイルを編集します。終えたらledgerファイルに追記で書き込みます。

```shell
$ RUST_LOG=info okane import --rules ~/ledger/import.yml ~/ledger/input_file.csv >> ~/ledger/output_path.ledger
```

Tips: 100%の自動化を目指すと無理が出るので、80~90%程度自動化できるといいやくらいに思ってると楽です。

#### 取り込み結果を対話的に確認する

`rewrite` ルールですべてを賄うのは難しいです。特に旅行中などわざわざルールに追加しなくても…と思うトランザクションもあるでしょう。そんなときは `--interactive` を付けると書き込む前に取り込み結果を確認・修正できます。アカウント名が補完されるので便利です。

```shell
$ okane import --rules ~/ledger/import.yml --interactive \
    --ledger ~/ledger/account.ledger -o ~/ledger/account.ledger ~/ledger/input_file.csv
```

`--ledger` オプションと `--output` (略して `-o`) を指定する必要があるので気をつけてください。

[![okane import --interactive のデモ](https://asciinema.org/a/UbMyEIDPO4eMjNzY.svg)](https://asciinema.org/a/UbMyEIDPO4eMjNzY)

取り込まれた取引がルールの判定結果とともに一覧表示され、カーソル位置の取引がプレビュー欄に描画されます。`a` でそのまま確定、`e` で口座の入力ダイアログが開き、`s` でスキップします。`w` で確定した取引を `--output` に追記して終了、`q` は何も書き込まずに中断します。

## ライセンス

このツールは [MIT License](LICENSE) でライセンスされています。
作者はこのソフトウェアの使用上生じた問題については責任を負いかねます。

[ledger official]: https://github.com/ledger/ledger/
[ledger document]: https://ledger-cli.org/doc/ledger3.html
