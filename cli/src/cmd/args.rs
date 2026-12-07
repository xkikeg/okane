//! What the user typed: the structs clap parses the command line into.
//!
//! These say nothing about whether the flags make sense together. Each one
//! `build()`s the matching command in [`super`], which holds only valid states,
//! so the commands never re-check their flags while running. Given a config
//! file, [`Cli::build`] first fills in what the command line left out from it
//! (the private `with_config()` methods); flags given on the command line
//! always win.

use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use clap::{Args, Subcommand};

use okane_core::report::query;

use super::config::{Config, ReportTable, UiTable};
use super::{
    AccountFilterMode, AccountsCmd, BalanceCmd, Command, ConversionMode, EvalCmd, EvalOptions,
    FlattenCmd, FormatCmd, ImportCmd, ImportMode, InvalidFlagError, MigemoOptions, PrimitiveCmd,
    RegisterCmd, SortKey, TagsCmd, UiCmd,
};
use crate::build::CLAP_LONG_VERSION;

#[derive(clap::Parser, Debug)]
#[clap(about, version, author, long_version = CLAP_LONG_VERSION)]
#[command(infer_subcommands = true)]
pub struct Cli {
    /// Don't read any config file.
    ///
    /// Without it, flag defaults are read from the user config
    /// (`$XDG_CONFIG_HOME/okane/config.toml`) and the nearest `okane.toml`,
    /// or only from `$OKANE_CONFIG` when it is set.
    #[arg(long)]
    no_config: bool,

    #[clap(subcommand)]
    command: CommandArgs,
}

impl Cli {
    /// Whether config files should be skipped.
    pub fn no_config(&self) -> bool {
        self.no_config
    }

    /// The command to run, or why the given flags don't describe one.
    ///
    /// The flags not given on the command line are taken from `config`, if
    /// any; pass `None` for [`Self::no_config`].
    pub fn build(mut self, config: Option<&Config>) -> Result<Command, InvalidFlagError> {
        // double check that we don't have --no-config set.
        // Caller should give None to avoid config load error.
        if !self.no_config
            && let Some(config) = config
        {
            self.command = self.command.with_config(config);
        }
        self.command.build()
    }
}

#[derive(Subcommand, Debug)]
enum CommandArgs {
    /// Import other format into ledger.
    Import(ImportArgs),
    /// Format the given file (in future it'll work without file arg)
    Format(FormatArgs),
    /// List all accounts in the file.
    Accounts(AccountsArgs),
    /// List all tags in the file.
    Tags(TagsArgs),
    /// Gives balance report.
    Balance(BalanceArgs),
    /// Gives register report.
    Register(RegisterArgs),
    /// Open an interactive terminal UI showing the balance report.
    Ui(UiArgs),
    /// Primitive is a set of commands which are primitive and suitable for debugging.
    Primitive(PrimitiveArgs),
}

impl CommandArgs {
    fn with_config(self, config: &Config) -> Self {
        match self {
            CommandArgs::Import(args) => CommandArgs::Import(args.with_config(config)),
            CommandArgs::Accounts(args) => CommandArgs::Accounts(args.with_config(config)),
            CommandArgs::Tags(args) => CommandArgs::Tags(args.with_config(config)),
            CommandArgs::Balance(args) => CommandArgs::Balance(args.with_config(config)),
            CommandArgs::Register(args) => CommandArgs::Register(args.with_config(config)),
            CommandArgs::Ui(args) => CommandArgs::Ui(args.with_config(config)),
            args @ (CommandArgs::Format(_) | CommandArgs::Primitive(_)) => args,
        }
    }

    fn build(self) -> Result<Command, InvalidFlagError> {
        Ok(match self {
            CommandArgs::Import(args) => Command::Import(args.build()?),
            CommandArgs::Format(args) => Command::Format(args.build()),
            CommandArgs::Accounts(args) => Command::Accounts(args.build()?),
            CommandArgs::Tags(args) => Command::Tags(args.build()?),
            CommandArgs::Balance(args) => Command::Balance(args.build()?),
            CommandArgs::Register(args) => Command::Register(args.build()?),
            CommandArgs::Ui(args) => Command::Ui(args.build()?),
            CommandArgs::Primitive(args) => Command::Primitive(args.build()?),
        })
    }
}

#[derive(Args, Debug)]
pub(super) struct ImportArgs {
    /// YAML file with the rules that say how to import each source file.
    ///
    /// Defaults to `rules` in the `[import]` table of the config file.
    #[arg(short = 'r', long, value_name = "FILE")]
    rules: Option<PathBuf>,

    /// Deprecated name of `--rules`, kept so that existing scripts still work.
    #[arg(
        short = 'c',
        long,
        value_name = "FILE",
        hide = true,
        conflicts_with = "rules"
    )]
    config: Option<PathBuf>,

    /// Review the imported transactions in an interactive TUI before writing.
    #[arg(long)]
    interactive: bool,

    /// Ledger file whose accounts feed the autocomplete (interactive only).
    ///
    /// Defaults to `ledger` in the `[import]` table of the config file,
    /// then to the top-level `source`.
    #[arg(long, value_name = "FILE", requires = "interactive")]
    ledger: Option<PathBuf>,

    /// Ledger file the reviewed transactions are appended to (interactive only).
    #[arg(short = 'o', long, value_name = "FILE", requires = "interactive")]
    output: Option<PathBuf>,

    source: PathBuf,
}

impl ImportArgs {
    fn with_config(self, config: &Config) -> Self {
        Self {
            rules: if self.rules.is_none() && self.config.is_none() {
                config.import.rules.clone()
            } else {
                self.rules
            },
            config: self.config,
            interactive: self.interactive,
            ledger: self
                .ledger
                .or_else(|| config.import_ledger().map(Path::to_owned)),
            output: self.output,
            source: self.source,
        }
    }

    fn build(self) -> Result<ImportCmd, InvalidFlagError> {
        let rules = match (self.rules, self.config) {
            (Some(rules), _) => rules,
            (None, Some(config)) => {
                eprintln!("warning: `--config` / `-c` is deprecated, use `--rules` / `-r` instead");
                config
            }
            (None, None) => {
                return Err(InvalidFlagError(
                    "--rules is required, unless `rules` is set in the `[import]` table of the config file"
                        .to_string(),
                ));
            }
        };
        let mode = match (self.interactive, self.ledger, self.output) {
            (false, _, _) => ImportMode::Batch,
            (true, Some(ledger), Some(output)) => ImportMode::Interactive { ledger, output },
            (true, _, _) => {
                return Err(InvalidFlagError(
                    "--interactive requires both --ledger and --output".to_string(),
                ));
            }
        };
        Ok(ImportCmd {
            rules,
            mode,
            source: self.source,
        })
    }
}

#[derive(Args, Debug)]
pub(super) struct FormatArgs {
    source: PathBuf,
}

impl FormatArgs {
    fn build(self) -> FormatCmd {
        FormatCmd {
            source: self.source,
        }
    }
}

#[derive(Args, Debug)]
struct PrimitiveArgs {
    #[command(subcommand)]
    command: PrimitiveCommandArgs,
}

impl PrimitiveArgs {
    fn build(self) -> Result<PrimitiveCmd, InvalidFlagError> {
        Ok(match self.command {
            PrimitiveCommandArgs::Format(args) => PrimitiveCmd::Format(args.build()),
            PrimitiveCommandArgs::Flatten(args) => PrimitiveCmd::Flatten(args.build()),
            PrimitiveCommandArgs::Eval(args) => PrimitiveCmd::Eval(args.build()?),
        })
    }
}

#[derive(Subcommand, Debug)]
enum PrimitiveCommandArgs {
    /// Format the given one ledger file, to stdout.
    Format(FormatArgs),
    /// Read the given one ledger file, recursively resolves include directives and print to stdout.
    Flatten(FlattenArgs),
    /// Evaluates the given value under given condition.
    Eval(EvalArgs),
}

#[derive(Args, Debug)]
struct FlattenArgs {
    source: PathBuf,
}

impl FlattenArgs {
    fn build(self) -> FlattenCmd {
        FlattenCmd {
            source: self.source,
        }
    }
}

#[derive(Args, Debug)]
struct EvalArgs {
    /// Date of the price.
    #[arg(long)]
    date: NaiveDate,

    #[command(flatten)]
    eval_options: EvalOptionsArgs,

    /// source of the Ledger file.
    #[arg(short = 'f', long = "file")]
    source: PathBuf,

    /// expression to evaluate.
    expression: Vec<String>,
}

impl EvalArgs {
    fn build(self) -> Result<EvalCmd, InvalidFlagError> {
        Ok(EvalCmd {
            date: self.date,
            eval_options: self.eval_options.build()?,
            source: self.source,
            expression: self.expression,
        })
    }
}

/// Ledger file of the commands that take nothing else positional.
#[derive(Args, Debug)]
struct LedgerFileArgs {
    /// Path to the Ledger file.
    ///
    /// Defaults to `source` in the config file.
    #[arg(short = 'f', long = "file", value_name = "FILE")]
    file: Option<PathBuf>,

    /// Path to the Ledger file, same as `--file`.
    #[arg(value_name = "SOURCE", conflicts_with = "file")]
    source: Option<PathBuf>,
}

impl LedgerFileArgs {
    fn with_config(self, config: &Config) -> Self {
        Self {
            file: if self.file.is_none() && self.source.is_none() {
                config.source.clone()
            } else {
                self.file
            },
            source: self.source,
        }
    }

    fn build(self) -> Result<PathBuf, InvalidFlagError> {
        self.file.or(self.source).ok_or_else(missing_ledger_file)
    }
}

fn missing_ledger_file() -> InvalidFlagError {
    InvalidFlagError(
        "no Ledger file given; pass it with --file, or set `source` in the config file".to_string(),
    )
}

/// The Ledger file of `balance` and `register`, whose positional arguments
/// are account patterns.
///
/// Without `--file` (or `source` in the config file), the first positional
/// argument is taken as the file instead, as before `--file` existed.
fn report_file(
    file: Option<PathBuf>,
    account: &mut Vec<String>,
) -> Result<PathBuf, InvalidFlagError> {
    if let Some(file) = file {
        return Ok(file);
    }
    if account.is_empty() {
        return Err(missing_ledger_file());
    }
    eprintln!(
        "warning: passing the Ledger file as the first argument is deprecated, use `--file` / `-f` instead"
    );
    Ok(PathBuf::from(account.remove(0)))
}

#[derive(Args, Debug)]
struct AccountsArgs {
    #[command(flatten)]
    file: LedgerFileArgs,
}

impl AccountsArgs {
    fn with_config(self, config: &Config) -> Self {
        Self {
            file: self.file.with_config(config),
        }
    }

    fn build(self) -> Result<AccountsCmd, InvalidFlagError> {
        Ok(AccountsCmd {
            source: self.file.build()?,
        })
    }
}

#[derive(Args, Debug)]
struct TagsArgs {
    #[command(flatten)]
    file: LedgerFileArgs,

    /// Print each tag as `key: value`, instead of the key alone.
    ///
    /// Tags without a value, such as `; :tag1:tag2:`, are still printed as the bare key.
    #[arg(long)]
    values: bool,
}

impl TagsArgs {
    fn with_config(self, config: &Config) -> Self {
        Self {
            file: self.file.with_config(config),
            values: self.values,
        }
    }

    fn build(self) -> Result<TagsCmd, InvalidFlagError> {
        Ok(TagsCmd {
            source: self.file.build()?,
            values: self.values,
        })
    }
}

#[derive(Args, Debug)]
struct BalanceArgs {
    #[command(flatten)]
    eval_options: EvalOptionsArgs,

    /// Path to the Ledger file.
    ///
    /// Defaults to `source` in the config file.
    #[arg(short = 'f', long = "file", value_name = "FILE")]
    file: Option<PathBuf>,

    /// [Optional] Accounts to report the balance.
    ///
    /// By default, each pattern is an unanchored regex matched against the account name.
    /// Use `--account-filter` to change the matching logic.
    ///
    /// If none are set, show all accounts.
    ///
    /// If any of them are non-existing accounts, those are simply skipped.
    ///
    /// Without `--file` or `source` in the config file, the first one is
    /// taken as the Ledger file instead, which is deprecated.
    #[arg(value_name = "ACCOUNT")]
    account: Vec<String>,
}

impl BalanceArgs {
    fn with_config(self, config: &Config) -> Self {
        Self {
            eval_options: self.eval_options.with_config(&config.balance()),
            file: self.file.or_else(|| config.source.clone()),
            account: self.account,
        }
    }

    fn build(mut self) -> Result<BalanceCmd, InvalidFlagError> {
        Ok(BalanceCmd {
            eval_options: self.eval_options.build()?,
            source: report_file(self.file, &mut self.account)?,
            account: self.account,
        })
    }
}

#[derive(Args, Debug)]
struct UiArgs {
    #[command(flatten)]
    eval_options: EvalOptionsArgs,

    /// Migemo dictionary, to search by romaji.
    ///
    /// Given a dictionary, `/` and `C-s` search (of accounts on the balance
    /// screen, payees on the register) can take a romaji query and match the
    /// Japanese it stands for: typing `ginkou` finds `資産:銀行`. `M-m` in the
    /// search bar switches between that and a plain regex search.
    ///
    /// It takes cmigemo's dictionary, such as
    /// `/usr/share/cmigemo/utf-8/migemo-dict`, or a static `migemo-sdict`
    /// saved from one, which loads faster. The query is expanded in-process;
    /// cmigemo itself is not needed.
    ///
    /// Defaults to `migemo-dict` in the `[ui]` table of the config file.
    #[arg(long, value_name = "FILE")]
    migemo_dict: Option<PathBuf>,

    /// Start the search in migemo (romaji) mode rather than regex mode.
    ///
    /// Either way `M-m` switches between them. Needs a `--migemo-dict`.
    /// Defaults to `migemo` in the `[ui]` table of the config file, then to
    /// true when there is a dictionary.
    #[arg(
        long,
        value_name = "BOOL",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
        action = clap::ArgAction::Set,
    )]
    migemo: Option<bool>,

    /// Refuse a malformed `--migemo-dict` dictionary, instead of repairing it
    /// as cmigemo does.
    ///
    /// `--migemo-strict=false` loads what cmigemo would. Defaults to
    /// `migemo-strict` in the `[ui]` table of the config file, then to true.
    #[arg(
        long,
        value_name = "BOOL",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
        action = clap::ArgAction::Set,
    )]
    migemo_strict: Option<bool>,

    /// How the amounts are drawn.
    ///
    /// `ledger` writes each commodity as its `format` in the Ledger file
    /// declares, such as `1,234.5 CHF` for `format 1,000.00 CHF`.
    /// `comma3dot` and `plain` write every commodity that way instead.
    /// Only the UI is affected: `balance` and `register` always print plain
    /// decimals, so that their output stays easy to process.
    ///
    /// Defaults to `amount-format` in the `[ui]` table of the config file,
    /// then to `ledger`.
    #[arg(long, value_enum)]
    amount_format: Option<crate::ui::report::AmountFormat>,

    #[command(flatten)]
    file: LedgerFileArgs,
}

impl UiArgs {
    fn with_config(self, config: &Config) -> Self {
        let UiTable {
            report,
            migemo,
            migemo_dict,
            migemo_strict,
            amount_format,
        } = config.ui();
        Self {
            eval_options: self.eval_options.with_config(&report),
            migemo_dict: self.migemo_dict.or(migemo_dict),
            migemo: self.migemo.or(migemo),
            migemo_strict: self.migemo_strict.or(migemo_strict),
            amount_format: self.amount_format.or(amount_format),
            file: self.file.with_config(config),
        }
    }

    fn build(self) -> Result<UiCmd, InvalidFlagError> {
        let migemo = match (self.migemo_dict, self.migemo) {
            (None, Some(true)) => {
                return Err(InvalidFlagError(
                    "--migemo needs a dictionary: --migemo-dict, or migemo-dict in [ui] of the config file"
                        .to_owned(),
                ));
            }
            (None, _) => None,
            (Some(dict), enabled) => Some(MigemoOptions {
                dict,
                strict: self.migemo_strict.unwrap_or(true),
                enabled: enabled.unwrap_or(true),
            }),
        };
        Ok(UiCmd {
            eval_options: self.eval_options.build()?,
            migemo,
            amount_format: self.amount_format.unwrap_or_default(),
            source: self.file.build()?,
        })
    }
}

#[derive(Args, Debug)]
struct RegisterArgs {
    #[command(flatten)]
    eval_options: EvalOptionsArgs,

    /// Sort order for the register rows.
    ///
    /// Defaults to `sort` in the `[register]` table of the config file,
    /// then to `original`.
    #[arg(long, value_enum)]
    sort: Option<SortKey>,

    /// Path to the Ledger file.
    ///
    /// Defaults to `source` in the config file.
    #[arg(short = 'f', long = "file", value_name = "FILE")]
    file: Option<PathBuf>,

    /// [Optional] Accounts to get register.
    ///
    /// By default, each pattern is an unanchored regex matched against the
    /// account name. an account is shown when it matches any pattern.
    /// Use `--account-filter` to change the matching logic.
    ///
    /// If none are set, show all accounts.
    ///
    /// If any of them are non-existing accounts, those are simply skipped.
    ///
    /// Without `--file` or `source` in the config file, the first one is
    /// taken as the Ledger file instead, which is deprecated.
    #[arg(value_name = "ACCOUNT")]
    account: Vec<String>,
}

impl RegisterArgs {
    fn with_config(self, config: &Config) -> Self {
        Self {
            eval_options: self.eval_options.with_config(&config.register().report),
            sort: self.sort.or_else(|| config.register().sort),
            file: self.file.or_else(|| config.source.clone()),
            account: self.account,
        }
    }

    fn build(mut self) -> Result<RegisterCmd, InvalidFlagError> {
        Ok(RegisterCmd {
            eval_options: self.eval_options.build()?,
            sort: self.sort.unwrap_or_default(),
            source: report_file(self.file, &mut self.account)?,
            account: self.account,
        })
    }
}

/// The evaluation flags shared by `balance`, `register`, `ui` and
/// `primitive eval`.
#[derive(Args, Debug)]
struct EvalOptionsArgs {
    /// Path to the Price DB.
    ///
    /// Defaults to `price-db` in the config file.
    #[arg(long)]
    price_db: Option<PathBuf>,

    /// Commodity used for the evaluation.
    ///
    /// When user specifies `--exchange=FOO`,
    /// all values in other commmodities are converted to FOO.
    ///
    /// Defaults to `exchange` in the config file.
    #[arg(short = 'X', long)]
    exchange: Option<String>,

    #[command(flatten)]
    conversion: ConversionArgs,

    /// Today's date in YYYY-mm-dd format.
    ///
    /// By default it points to the current local date.
    /// This value is used in `--current`, as well as currency conversion.
    #[arg(long, visible_alias("now"),default_value_t = chrono::Local::now().date_naive())]
    today: NaiveDate,

    /// Beginning of date range (inclusive).
    ///
    /// If specified, only transaction with the date equals/after `--start` is considered.
    #[arg(long, visible_alias("begin"))]
    start: Option<NaiveDate>,

    /// End of date range (exclusive).
    ///
    /// If specified, only transaction with the date before `--end` is considered.
    #[arg(long)]
    end: Option<NaiveDate>,

    /// If specified, sets the end date to `--today`.
    ///
    /// If this is specified with `--end`, it causes an error.
    #[arg(long, default_value_t)]
    current: bool,

    /// Controls the account filter mode.
    ///
    /// Defaults to `account-filter` in the config file, then to `regex`.
    #[arg(long, value_enum)]
    account_filter: Option<AccountFilterMode>,
}

/// `--conversion` and its shorthands, of which at most one can be given.
#[derive(Args, Debug)]
#[group(multiple = false)]
struct ConversionArgs {
    /// Which date's rate `--exchange` converts at.
    ///
    /// Defaults to `conversion` in the config file, then to `up-to-date`.
    #[arg(long, value_enum)]
    conversion: Option<ConversionMode>,

    /// Shorthand for `--conversion=historical`.
    #[arg(long)]
    historical: bool,

    /// Shorthand for `--conversion=up-to-date`.
    #[arg(long)]
    up_to_date: bool,
}

impl ConversionArgs {
    /// The mode given on the command line, in whichever spelling.
    fn mode(&self) -> Option<ConversionMode> {
        if self.historical {
            Some(ConversionMode::Historical)
        } else if self.up_to_date {
            Some(ConversionMode::UpToDate)
        } else {
            self.conversion
        }
    }

    /// Falls back to `default` when no mode was given on the command line.
    fn or(self, default: Option<ConversionMode>) -> Self {
        Self {
            conversion: self.mode().or(default),
            historical: false,
            up_to_date: false,
        }
    }
}

impl EvalOptionsArgs {
    /// Fills the flags not given on the command line from `table`.
    fn with_config(self, table: &ReportTable) -> Self {
        Self {
            price_db: self.price_db.or_else(|| table.price_db.clone()),
            exchange: self.exchange.or_else(|| table.exchange.clone()),
            conversion: self.conversion.or(table.conversion),
            today: self.today,
            start: self.start,
            end: self.end,
            current: self.current,
            account_filter: self.account_filter.or(table.account_filter),
        }
    }

    /// Resolves `--current` into the end of the date range, which is the only
    /// form the commands use.
    fn build(self) -> Result<EvalOptions, InvalidFlagError> {
        let end = match (self.current, self.end) {
            (true, Some(_)) => {
                return Err(InvalidFlagError(
                    "--current and --end cannot be set simultaneously".to_string(),
                ));
            }
            (true, None) => Some(self.today.succ_opt().ok_or_else(|| {
                InvalidFlagError(format!("cannot compute one day after today {}", self.today))
            })?),
            (false, end) => end,
        };
        Ok(EvalOptions {
            price_db: self.price_db,
            exchange: self.exchange,
            conversion: self.conversion.mode().unwrap_or_default(),
            today: self.today,
            date_range: query::DateRange {
                start: self.start,
                end,
            },
            account_filter: self.account_filter.unwrap_or_default(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use assert_matches::assert_matches;
    use clap::Parser as _;

    use crate::cmd::config;

    #[test]
    fn verify_command() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    fn parse(args: &[&str]) -> Cli {
        Cli::try_parse_from(std::iter::once("okane").chain(args.iter().copied()))
            .expect("the flags must parse")
    }

    /// Parses `okane <args>` and builds the command with `config`.
    fn build_with(args: &[&str], config: &Config) -> Result<Command, InvalidFlagError> {
        parse(args).build(Some(config))
    }

    /// Parses `okane <args>` and builds the command, without a config file.
    fn build(args: &[&str]) -> Result<Command, InvalidFlagError> {
        parse(args).build(None)
    }

    fn balance(cmd: Result<Command, InvalidFlagError>) -> BalanceCmd {
        assert_matches!(cmd, Ok(Command::Balance(cmd)) => cmd)
    }

    /// A config setting `conversion` and `account-filter` for every report.
    fn report_config() -> Config {
        Config::builder()
            .report(ReportTable {
                conversion: Some(ConversionMode::Historical),
                account_filter: Some(AccountFilterMode::Exact),
                ..ReportTable::default()
            })
            .build()
    }

    #[test]
    fn config_fills_flags_not_given() {
        let cmd = balance(build_with(&["balance", "-f", "x.ledger"], &report_config()));
        assert_eq!(cmd.eval_options.conversion, ConversionMode::Historical);
        assert_eq!(cmd.eval_options.account_filter, AccountFilterMode::Exact);
    }

    #[test]
    fn flags_win_over_config() {
        let cmd = balance(build_with(
            &[
                "balance",
                "-f",
                "x.ledger",
                "--up-to-date",
                "--account-filter=regex",
            ],
            &report_config(),
        ));
        assert_eq!(cmd.eval_options.conversion, ConversionMode::UpToDate);
        assert_eq!(cmd.eval_options.account_filter, AccountFilterMode::Regex);
    }

    #[test]
    fn conversion_flag_and_shorthands_give_the_same_mode() {
        let config = Config::default();
        for (flag, want) in [
            ("--conversion=historical", ConversionMode::Historical),
            ("--historical", ConversionMode::Historical),
            ("--conversion=up-to-date", ConversionMode::UpToDate),
            ("--up-to-date", ConversionMode::UpToDate),
        ] {
            let cmd = balance(build_with(&["balance", "-f", "x.ledger", flag], &config));
            assert_eq!(cmd.eval_options.conversion, want, "flag: {flag}");
        }
        let cmd = balance(build_with(&["balance", "-f", "x.ledger"], &config));
        assert_eq!(cmd.eval_options.conversion, ConversionMode::UpToDate);
    }

    #[test]
    fn conversion_flags_conflict_with_each_other() {
        for args in [
            ["--historical", "--up-to-date"],
            ["--conversion=up-to-date", "--historical"],
            ["--up-to-date", "--conversion=historical"],
        ] {
            let err = Cli::try_parse_from(
                ["okane", "balance", "-f", "x.ledger"]
                    .into_iter()
                    .chain(args),
            )
            .expect_err("conflicting flags must not parse");
            assert_eq!(
                err.kind(),
                clap::error::ErrorKind::ArgumentConflict,
                "args: {args:?}"
            );
        }
    }

    #[test]
    fn report_file_comes_from_file_flag_then_config_then_first_positional() {
        let config = Config::builder().source("config.ledger").build();
        let cmd = balance(build_with(
            &["balance", "-f", "x.ledger", "Assets"],
            &config,
        ));
        assert_eq!(cmd.source, PathBuf::from("x.ledger"));
        assert_eq!(cmd.account, ["Assets"]);

        let cmd = balance(build_with(&["balance", "Assets"], &config));
        assert_eq!(cmd.source, PathBuf::from("config.ledger"));
        assert_eq!(cmd.account, ["Assets"]);

        let cmd = balance(build(&["balance", "legacy.ledger", "Assets"]));
        assert_eq!(cmd.source, PathBuf::from("legacy.ledger"));
        assert_eq!(cmd.account, ["Assets"]);
    }

    #[test]
    fn missing_ledger_file_is_a_flag_error() {
        let expected = "invalid flag: no Ledger file given; pass it with --file, or set `source` in the config file";
        assert_eq!(build(&["balance"]).unwrap_err().to_string(), expected);
        assert_eq!(build(&["accounts"]).unwrap_err().to_string(), expected);
    }

    #[test]
    fn register_sort_comes_from_config_then_defaults_to_date() {
        let config = Config::builder()
            .register(config::RegisterTable {
                sort: Some(SortKey::Original),
                ..Default::default()
            })
            .build();
        let cmd = build_with(&["register", "-f", "x.ledger"], &config);
        let cmd = assert_matches!(cmd, Ok(Command::Register(cmd)) => cmd);
        assert_eq!(cmd.sort, SortKey::Original);
        let cmd = build(&["register", "-f", "x.ledger"]);
        let cmd = assert_matches!(cmd, Ok(Command::Register(cmd)) => cmd);
        assert_eq!(cmd.sort, SortKey::Date);
    }

    #[test]
    fn ledger_file_comes_from_flags_then_config() {
        let config = Config::builder().source("config.ledger").build();
        let source = |args: &[&str]| {
            let cmd = build_with(args, &config);
            assert_matches!(cmd, Ok(Command::Accounts(cmd)) => cmd.source)
        };
        assert_eq!(
            source(&["accounts", "-f", "x.ledger"]),
            Path::new("x.ledger")
        );
        assert_eq!(source(&["accounts", "y.ledger"]), Path::new("y.ledger"));
        assert_eq!(source(&["accounts"]), Path::new("config.ledger"));
    }

    #[test]
    fn ui_takes_source_and_ui_table_from_config() {
        let config = Config::builder()
            .source("config.ledger")
            .report(ReportTable {
                exchange: Some("JPY".to_owned()),
                ..ReportTable::default()
            })
            .ui(UiTable {
                report: ReportTable {
                    conversion: Some(ConversionMode::Historical),
                    ..ReportTable::default()
                },
                ..UiTable::default()
            })
            .build();
        let cmd = build_with(&["ui"], &config);
        let cmd = assert_matches!(cmd, Ok(Command::Ui(cmd)) => cmd);
        assert_eq!(cmd.source, Path::new("config.ledger"));
        assert_eq!(cmd.eval_options.exchange.as_deref(), Some("JPY"));
        assert_eq!(cmd.eval_options.conversion, ConversionMode::Historical);
    }

    #[test]
    fn commands_without_config_keys_ignore_config() {
        let config = Config::builder().source("config.ledger").build();
        let cmd = build_with(&["format", "x.ledger"], &config);
        assert_matches!(cmd, Ok(Command::Format(cmd)) if cmd.source == Path::new("x.ledger"));
        let cmd = build_with(&["primitive", "flatten", "x.ledger"], &config);
        assert_matches!(
            cmd,
            Ok(Command::Primitive(PrimitiveCmd::Flatten(cmd))) if cmd.source == Path::new("x.ledger")
        );
    }

    #[test]
    fn import_rules_come_from_flags_then_config() {
        let config = Config::builder()
            .import(config::ImportTable {
                rules: Some(PathBuf::from("config.yml")),
                ledger: None,
            })
            .build();
        let rules = |args: &[&str]| {
            let cmd = build_with(args, &config);
            assert_matches!(cmd, Ok(Command::Import(cmd)) => cmd.rules)
        };
        assert_eq!(
            rules(&["import", "--rules", "cli.yml", "in.csv"]),
            Path::new("cli.yml")
        );
        assert_eq!(
            rules(&["import", "-c", "old.yml", "in.csv"]),
            Path::new("old.yml")
        );
        assert_eq!(rules(&["import", "in.csv"]), Path::new("config.yml"));
    }

    fn import_args(interactive: bool, ledger: bool, output: bool) -> ImportArgs {
        ImportArgs {
            rules: Some(PathBuf::from("rules.yml")),
            config: None,
            interactive,
            ledger: ledger.then(|| PathBuf::from("root.ledger")),
            output: output.then(|| PathBuf::from("out.ledger")),
            source: PathBuf::from("source.csv"),
        }
    }

    #[test]
    fn import_build_accepts_batch_mode() {
        let cmd = import_args(false, false, false).build().unwrap();
        assert_eq!(cmd.rules, PathBuf::from("rules.yml"));
        assert_matches!(cmd.mode, ImportMode::Batch);
    }

    #[test]
    fn import_build_accepts_interactive_with_all_flags() {
        let cmd = import_args(true, true, true).build().unwrap();
        assert_matches!(
            cmd.mode,
            ImportMode::Interactive { ledger, output }
                if ledger.as_os_str() == "root.ledger" && output.as_os_str() == "out.ledger"
        );
    }

    #[test]
    fn import_build_takes_rules_from_deprecated_config() {
        let args = ImportArgs {
            rules: None,
            config: Some(PathBuf::from("old.yml")),
            ..import_args(false, false, false)
        };
        assert_eq!(args.build().unwrap().rules, PathBuf::from("old.yml"));
    }

    #[test]
    fn import_build_rejects_missing_rules() {
        let args = ImportArgs {
            rules: None,
            ..import_args(false, false, false)
        };
        let err = args.build().unwrap_err();
        assert_eq!(
            err.to_string(),
            "invalid flag: --rules is required, unless `rules` is set in the `[import]` table of the config file"
        );
    }

    #[test]
    fn import_build_rejects_interactive_without_ledger_or_output() {
        assert!(import_args(true, false, true).build().is_err());
        assert!(import_args(true, true, false).build().is_err());
        assert!(import_args(true, false, false).build().is_err());
    }

    fn ui_migemo(args: &[&str], config: &Config) -> Result<Option<MigemoOptions>, String> {
        let args = [&["ui"][..], args, &["a.ledger"]].concat();
        match build_with(&args, config) {
            Ok(Command::Ui(cmd)) => Ok(cmd.migemo),
            Ok(other) => panic!("not ui: {other:?}"),
            Err(err) => Err(err.to_string()),
        }
    }

    fn migemo_options(dict: &str, strict: bool, enabled: bool) -> MigemoOptions {
        MigemoOptions {
            dict: PathBuf::from(dict),
            strict,
            enabled,
        }
    }

    #[test]
    fn ui_migemo_flags_default_to_strict_and_enabled() {
        let none = Config::default();
        assert_eq!(ui_migemo(&[], &none), Ok(None));
        for (flags, strict, enabled) in [
            (&[][..], true, true),
            (&["--migemo-strict"][..], true, true),
            (&["--migemo-strict=false"][..], false, true),
            (&["--migemo"][..], true, true),
            (&["--migemo=false"][..], true, false),
        ] {
            let args = [&["--migemo-dict", "dict"][..], flags].concat();
            assert_eq!(
                ui_migemo(&args, &none),
                Ok(Some(migemo_options("dict", strict, enabled))),
                "{flags:?}"
            );
        }
    }

    #[test]
    fn ui_migemo_needs_a_dictionary() {
        let none = Config::default();
        let err = ui_migemo(&["--migemo"], &none).unwrap_err();
        assert!(err.contains("--migemo needs a dictionary"), "{err}");
        // Turning off what is not there is fine, as is strictness for it.
        assert_eq!(ui_migemo(&["--migemo=false"], &none), Ok(None));
        assert_eq!(ui_migemo(&["--migemo-strict=false"], &none), Ok(None));
    }

    #[test]
    fn ui_migemo_flags_come_from_ui_table_then_command_line() {
        let config = Config::builder()
            .ui(UiTable {
                migemo: Some(false),
                migemo_dict: Some(PathBuf::from("/config/dict")),
                migemo_strict: Some(false),
                ..UiTable::default()
            })
            .build();
        assert_eq!(
            ui_migemo(&[], &config),
            Ok(Some(migemo_options("/config/dict", false, false)))
        );
        assert_eq!(
            ui_migemo(
                &["--migemo", "--migemo-strict", "--migemo-dict", "dict"],
                &config
            ),
            Ok(Some(migemo_options("dict", true, true)))
        );
    }

    #[test]
    fn ui_amount_format_comes_from_flag_then_ui_table() {
        use crate::ui::report::AmountFormat;
        let amount_format = |args: &[&str], config: &Config| {
            let args = [&["ui"][..], args, &["a.ledger"]].concat();
            match build_with(&args, config) {
                Ok(Command::Ui(cmd)) => cmd.amount_format,
                other => panic!("not ui: {other:?}"),
            }
        };
        let none = Config::default();
        assert_eq!(amount_format(&[], &none), AmountFormat::Ledger);
        let config = Config::builder()
            .ui(UiTable {
                amount_format: Some(AmountFormat::Plain),
                ..UiTable::default()
            })
            .build();
        assert_eq!(amount_format(&[], &config), AmountFormat::Plain);
        assert_eq!(
            amount_format(&["--amount-format=comma3dot"], &config),
            AmountFormat::Comma3dot
        );
    }

    #[test]
    fn eval_options_resolve_current_to_the_day_after_today() {
        let cmd = balance(build(&[
            "balance",
            "--today=2024-03-31",
            "--current",
            "-f",
            "a.ledger",
        ]));
        assert_eq!(
            cmd.eval_options.date_range.end,
            NaiveDate::from_ymd_opt(2024, 4, 1)
        );
    }

    #[test]
    fn eval_options_keep_end_without_current() {
        let cmd = build(&[
            "register",
            "--start=2024-01-01",
            "--end=2024-02-01",
            "-f",
            "a.ledger",
        ]);
        let cmd = assert_matches!(cmd, Ok(Command::Register(cmd)) => cmd);
        assert_eq!(
            cmd.eval_options.date_range.start,
            NaiveDate::from_ymd_opt(2024, 1, 1)
        );
        assert_eq!(
            cmd.eval_options.date_range.end,
            NaiveDate::from_ymd_opt(2024, 2, 1)
        );
    }

    #[test]
    fn eval_options_reject_current_with_end() {
        let err = build(&["ui", "--current", "--end=2024-02-01", "-f", "a.ledger"]).unwrap_err();
        assert_eq!(
            err.to_string(),
            "invalid flag: --current and --end cannot be set simultaneously"
        );
    }

    #[test]
    fn eval_options_reject_current_on_the_last_representable_day() {
        let today = NaiveDate::MAX.to_string();
        let err =
            build(&["balance", "--today", &today, "--current", "-f", "a.ledger"]).unwrap_err();
        assert_eq!(
            err.to_string(),
            format!("invalid flag: cannot compute one day after today {today}")
        );
    }
}
