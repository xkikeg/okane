use std::ffi::OsStr;
use std::io::Write;
use std::path::PathBuf;

use rstest::rstest;

pub mod testing;

#[ctor::ctor(unsafe)]
fn init() {
    env_logger::init();
}

#[rstest]
fn balance_default(
    #[base_dir = "../testdata/report"]
    #[files("*.ledger")]
    input: PathBuf,
) {
    println!("test input file path: {}", input.display());
    let mut golden_path = input.clone();
    let filename = golden_path.file_name().unwrap().to_owned();
    assert!(golden_path.pop());
    golden_path.push("golden");
    golden_path.push(filename);
    assert!(
        golden_path.set_extension("golden.balance.default.txt"),
        "failed to set extension .ledger to input {}",
        input.display()
    );
    log::info!("golden_path: {}", golden_path.display());
    let golden = okane_golden::Golden::new(golden_path).unwrap();

    let result = testing::okane()
        .args(["balance".as_ref(), "-f".as_ref(), input.as_os_str()])
        .assert()
        .success();

    let output = result.get_output();
    std::io::stderr().write_all(&output.stderr).unwrap();
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    golden.assert(stdout);
}

#[rstest]
fn balance_filter_exact(
    #[base_dir = "../testdata/report"]
    #[files("single_commodity.ledger")]
    input: PathBuf,
) {
    println!("test input file path: {}", input.display());
    let mut golden_path = input.clone();
    let filename = golden_path.file_name().unwrap().to_owned();
    assert!(golden_path.pop());
    golden_path.push("golden");
    golden_path.push(filename);
    assert!(
        golden_path.set_extension("golden.balance.account_filter_exact.txt"),
        "failed to set extension .ledger to input {}",
        input.display()
    );
    log::info!("golden_path: {}", golden_path.display());
    let golden = okane_golden::Golden::new(golden_path).unwrap();

    let result = testing::okane()
        .args([
            "balance".as_ref(),
            "-f".as_ref(),
            input.as_os_str(),
            "--account-filter=exact".as_ref(),
            "Assets:Banks:あおによし".as_ref(),
            "Liabilities:Cards:Card X".as_ref(),
        ])
        .assert()
        .success();

    let output = result.get_output();
    std::io::stderr().write_all(&output.stderr).unwrap();
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    golden.assert(stdout);
}

#[rstest]
fn balance_filter_regex(
    #[base_dir = "../testdata/report"]
    #[files("single_commodity.ledger")]
    input: PathBuf,
) {
    println!("test input file path: {}", input.display());
    let mut golden_path = input.clone();
    let filename = golden_path.file_name().unwrap().to_owned();
    assert!(golden_path.pop());
    golden_path.push("golden");
    golden_path.push(filename);
    assert!(
        golden_path.set_extension("golden.balance.account_filter_regex.txt"),
        "failed to set extension .ledger to input {}",
        input.display()
    );
    log::info!("golden_path: {}", golden_path.display());
    let golden = okane_golden::Golden::new(golden_path).unwrap();

    let result = testing::okane()
        .args([
            "balance".as_ref(),
            "-f".as_ref(),
            input.as_os_str(),
            "Assets:Banks".as_ref(),
            "Cards".as_ref(),
        ])
        .assert()
        .success();

    let output = result.get_output();
    std::io::stderr().write_all(&output.stderr).unwrap();
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    golden.assert(stdout);
}

#[rstest]
fn balance_in_jpy_up_to_date(
    #[base_dir = "../testdata/report"]
    #[files("multi_commodity.ledger")]
    input: PathBuf,
) {
    let mut golden_path = input.clone();
    let filename = golden_path.file_name().unwrap().to_owned();
    assert!(golden_path.pop());
    golden_path.push("golden");
    golden_path.push(filename);
    assert!(
        golden_path.set_extension("golden.balance.in_jpy_up_to_date.txt"),
        "failed to set extension .ledger to input {}",
        input.display()
    );
    log::info!("golden_path: {}", golden_path.display());
    let golden = okane_golden::Golden::new(golden_path).unwrap();

    let result = testing::okane()
        .args([
            "balance".as_ref(),
            "-f".as_ref(),
            input.as_os_str(),
            OsStr::new("-X"),
            OsStr::new("JPY"),
        ])
        .assert()
        .success();

    let output = result.get_output();
    std::io::stderr().write_all(&output.stderr).unwrap();
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    golden.assert(stdout);
}

#[rstest]
fn balance_in_chf_up_to_date_price_db(
    #[base_dir = "../testdata/report"]
    #[files("*.ledger")]
    input: PathBuf,
) {
    let mut golden_path = input.clone();
    let filename = golden_path.file_name().unwrap().to_owned();
    assert!(golden_path.pop());
    golden_path.push("golden");
    golden_path.push(filename);
    assert!(
        golden_path.set_extension("golden.balance.in_chf_up_to_date_price_db.txt"),
        "failed to set extension .ledger to input {}",
        input.display()
    );
    log::info!("golden_path: {}", golden_path.display());
    let golden = okane_golden::Golden::new(golden_path).unwrap();
    let price_db_path = testing::TESTDATA_DIR.join("report/price_db.txt");

    let result = testing::okane()
        .args([
            "balance".as_ref(),
            "-f".as_ref(),
            input.as_os_str(),
            OsStr::new("-X"),
            OsStr::new("CHF"),
            OsStr::new("--price-db"),
            price_db_path.as_os_str(),
        ])
        .assert()
        .success();

    let output = result.get_output();
    std::io::stderr().write_all(&output.stderr).unwrap();
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    golden.assert(stdout);
}

#[rstest]
fn balance_in_chf_up_to_date_follows_end(
    #[base_dir = "../testdata/report"]
    #[files("multi_commodity.ledger")]
    input: PathBuf,
) {
    let mut golden_path = input.clone();
    let filename = golden_path.file_name().unwrap().to_owned();
    assert!(golden_path.pop());
    golden_path.push("golden");
    golden_path.push(filename);
    assert!(
        golden_path.set_extension("golden.balance.in_chf_up_to_date_end.txt"),
        "failed to set extension .ledger to input {}",
        input.display()
    );
    log::info!("golden_path: {}", golden_path.display());
    let golden = okane_golden::Golden::new(golden_path).unwrap();
    let price_db_path = testing::TESTDATA_DIR.join("report/price_db.txt");

    let result = testing::okane()
        .args([
            "balance".as_ref(),
            "-f".as_ref(),
            input.as_os_str(),
            OsStr::new("-X"),
            OsStr::new("CHF"),
            OsStr::new("--price-db"),
            price_db_path.as_os_str(),
            OsStr::new("--end"),
            OsStr::new("2024-02-21"),
        ])
        .assert()
        .success();

    let output = result.get_output();
    std::io::stderr().write_all(&output.stderr).unwrap();
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    golden.assert(stdout);
}

#[rstest]
fn balance_in_usd_historical(
    #[base_dir = "../testdata/report"]
    #[files("multi_commodity.ledger")]
    input: PathBuf,
) {
    let mut golden_path = input.clone();
    let filename = golden_path.file_name().unwrap().to_owned();
    assert!(golden_path.pop());
    golden_path.push("golden");
    golden_path.push(filename);
    assert!(
        golden_path.set_extension("golden.balance.in_usd_historical.txt"),
        "failed to set extension .ledger to input {}",
        input.display()
    );
    log::info!("golden_path: {}", golden_path.display());
    let golden = okane_golden::Golden::new(golden_path).unwrap();

    let result = testing::okane()
        .args([
            "balance".as_ref(),
            "-f".as_ref(),
            input.as_os_str(),
            OsStr::new("-X"),
            OsStr::new("USD"),
            OsStr::new("--historical"),
        ])
        .assert()
        .success();

    let output = result.get_output();
    std::io::stderr().write_all(&output.stderr).unwrap();
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    golden.assert(stdout);
}

#[rstest]
fn balance_cel_filter(
    #[base_dir = "../testdata/report"]
    #[files("single_commodity.ledger")]
    input: PathBuf,
) {
    let mut golden_path = input.clone();
    let filename = golden_path.file_name().unwrap().to_owned();
    assert!(golden_path.pop());
    golden_path.push("golden");
    golden_path.push(filename);
    assert!(
        golden_path.set_extension("golden.balance.cel_filter.txt"),
        "failed to set extension .ledger to input {}",
        input.display()
    );
    log::info!("golden_path: {}", golden_path.display());
    let golden = okane_golden::Golden::new(golden_path).unwrap();

    let result = assert_cmd::Command::new(&*testing::BIN_PATH)
        .args([
            "balance".as_ref(),
            input.as_os_str(),
            OsStr::new("--filter"),
            OsStr::new(r#"date >= date("2024-02-01") && state != "pending""#),
        ])
        .assert()
        .success();

    let output = result.get_output();
    std::io::stderr().write_all(&output.stderr).unwrap();
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    golden.assert(stdout);
}

#[rstest]
fn balance_cel_filter_amount(
    #[base_dir = "../testdata/report"]
    #[files("single_commodity.ledger")]
    input: PathBuf,
) {
    let mut golden_path = input.clone();
    let filename = golden_path.file_name().unwrap().to_owned();
    assert!(golden_path.pop());
    golden_path.push("golden");
    golden_path.push(filename);
    assert!(
        golden_path.set_extension("golden.balance.cel_filter_amount.txt"),
        "failed to set extension .ledger to input {}",
        input.display()
    );
    let golden = okane_golden::Golden::new(golden_path).unwrap();

    // Postings of at least 10,000 JPY either way.
    let result = assert_cmd::Command::new(&*testing::BIN_PATH)
        .args([
            "balance".as_ref(),
            input.as_os_str(),
            OsStr::new("--filter"),
            OsStr::new(r#"amount.abs() >= amount("10,000 JPY")"#),
        ])
        .assert()
        .success();

    let output = result.get_output();
    std::io::stderr().write_all(&output.stderr).unwrap();
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    golden.assert(stdout);
}
