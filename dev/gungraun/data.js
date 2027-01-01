window.BENCHMARK_DATA = {
  "lastUpdate": 1798806817386,
  "repoUrl": "https://github.com/xkikeg/okane",
  "entries": {
    "Gungraun Benchmark": [
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "e00b5a3ba1579806e35eed73f52782ae12f28dd4",
          "message": "bench: add gungraun instruction-count benchmark\n\nWall-time benches on GitHub-hosted runners mostly measure which CPU the\njob landed on. Add report_gungraun, which counts instructions with\nValgrind's Callgrind for the same report operations on the small\ndataset, and run it in a separate workflow.\n\nThe workflow only reports for now: on PRs it compares against the base\ncommit and writes the result to the job summary, without failing. The\nexisting wall-time job is unchanged, so we can compare how noisy each one\nis before deciding what PRs should fail on.\n\nResults also go to github-action-benchmark: on main they are stored in\ngh-pages under dev/gungraun, separate from the wall-time chart; on PRs\nthe job summary compares them against the latest main result.\n\nLocally, two runs differ by at most 0.03% per case, except the ~49k\ninstruction conversion_up_to_date balance case at 0.5%.\n\nRefs #625.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T09:38:08+01:00",
          "tree_id": "016776c88a0defd1a385ed89cc49ce7e7e0c667f",
          "url": "https://github.com/xkikeg/okane/commit/e00b5a3ba1579806e35eed73f52782ae12f28dd4"
        },
        "date": 1794213584833,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 120644589,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 174122163,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 37590885,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 35527440,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 50297,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 11031907,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 758050,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28338788,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30473729,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184216,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838802,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12873790,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4758877,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "39dc968ddeb2cfa4c7cdeb83b8cc0288a28deb7a",
          "message": "Use lz4 package instead of liblz4-tool.\n\nhttps://packages.ubuntu.com/noble/liblz4-tool\nThe package was already transitional in 24.04,\nand 26.04 doesn't support it anymore.",
          "timestamp": "2026-11-12T10:50:34+01:00",
          "tree_id": "317e0cdf6e845bbcfcfcbaaeb7fb954ee09a600b",
          "url": "https://github.com/xkikeg/okane/commit/39dc968ddeb2cfa4c7cdeb83b8cc0288a28deb7a"
        },
        "date": 1794477147960,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119245691,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 169709217,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36176244,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34110515,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47540,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422187,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26913670,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29055944,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12531776,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4758810,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "0c148ac1046e68dfa85e26238e8dfafff9070cd6",
          "message": "Create MergeOwned trait for structs.\n\nWe used to implement Merge directly, with implementing\nmerge_from with clone().\nBut for T: Default, we can use mem::take() which is cheaper.\nSo we split MergeOwned for these types,\nand provided a macro to implement Merge for MergeOwned types.\nAvoided the blanket implementation, but it might be possible\nto adopt it instead later.",
          "timestamp": "2026-11-12T11:19:10+01:00",
          "tree_id": "4c39a5b9aad1dde86d61bcb0c8d077b549e3adb5",
          "url": "https://github.com/xkikeg/okane/commit/0c148ac1046e68dfa85e26238e8dfafff9070cd6"
        },
        "date": 1794478859691,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119250962,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 169693696,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36184164,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34108598,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47312,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422329,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26918417,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29051913,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12532261,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4758810,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "3ea94ec2f080ddba7251783b57485feaad8b05bf",
          "message": "build(deps): bump taiki-e/install-action from 2.89.0 to 2.90.3\n\nBumps [taiki-e/install-action](https://github.com/taiki-e/install-action) from 2.89.0 to 2.90.3.\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/1919c4a95903d2c33e4a221102edca87309fc14b...cfdb7ed4ccc7c7dce37759eae89dc5674b469b39)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.90.3\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-11-13T08:22:08+01:00",
          "tree_id": "790582e79b6836da19c88acefcc68879e2babecb",
          "url": "https://github.com/xkikeg/okane/commit/3ea94ec2f080ddba7251783b57485feaad8b05bf"
        },
        "date": 1794554671007,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119223990,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 169665248,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36221458,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34151182,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47039,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422153,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26967439,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29097420,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12531612,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "e844e336c3dc082365d240a6445d710ce64cf5f6",
          "message": "parse: accept prefix commodity only through a named function\n\n`Amount::try_from(&str)` accepted the commodity on either side, though\nLedger files only take it after the value. Its only caller relying on\nthe prefix form was the CSV importer, which reads values such as\n`$6.96` and drops the commodity.\n\nMake `TryFrom` take the posting syntax only, and expose the old\nbehaviour as `parse::amount_with_prefix_commodity` for the importer.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-17T07:38:37+01:00",
          "tree_id": "d127a1784d5ceb3e28169f8ae5196f3843c58da6",
          "url": "https://github.com/xkikeg/okane/commit/e844e336c3dc082365d240a6445d710ce64cf5f6"
        },
        "date": 1794897641909,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119224413,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 169658713,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36225500,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34154917,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47065,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422620,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26965183,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29099199,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12531859,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "a0b691a0fd5c2eedc51d2639ad0157c31be180fb",
          "message": "build(deps): bump softprops/action-gh-release from 3.0.3 to 3.0.4\n\nBumps [softprops/action-gh-release](https://github.com/softprops/action-gh-release) from 3.0.3 to 3.0.4.\n- [Release notes](https://github.com/softprops/action-gh-release/releases)\n- [Changelog](https://github.com/softprops/action-gh-release/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/softprops/action-gh-release/compare/efb35369e0ad2afab669f228072c1b0d510eae64...8a0cd651e5b2365bd640854a3fa5dfc70e4875f3)\n\n---\nupdated-dependencies:\n- dependency-name: softprops/action-gh-release\n  dependency-version: 3.0.4\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-11-17T07:45:08+01:00",
          "tree_id": "a3df601fae2cd5f973832842b3e987cd92678e1c",
          "url": "https://github.com/xkikeg/okane/commit/a0b691a0fd5c2eedc51d2639ad0157c31be180fb"
        },
        "date": 1794897995291,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119225557,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 169687434,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36230544,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34150812,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 46839,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422114,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26967473,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29102832,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12531926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "acbdf29bb2b51726f1e4bfd8790782eb797600f8",
          "message": "Bump pretty_decimal to 0.3\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-17T10:03:38+01:00",
          "tree_id": "aad2e0dfed6700ef90810414f3702d4998ae7c80",
          "url": "https://github.com/xkikeg/okane/commit/acbdf29bb2b51726f1e4bfd8790782eb797600f8"
        },
        "date": 1794906323842,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119737733,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170176051,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36227456,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34174237,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 46751,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10421548,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26967091,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29101550,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12531501,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "17a99c4ae67a6dd3d7d3c5cc9e012045abc84523",
          "message": "parse: fix hang on a parse error at the end of input\n\nParseError::new looked for the end of the error span with an unbounded\n`(offset + 1..)` range. `is_char_boundary` is false past the end of\nthe string, so an error at the end of the input, such as\n`ValueExpr::try_from(\"\")`, walked up usize forever.\n\nBound the range by the input length, so the span is empty at the end.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-17T10:05:33+01:00",
          "tree_id": "46667932cacbbd9774ed0e65d0b4ece2ceee950f",
          "url": "https://github.com/xkikeg/okane/commit/17a99c4ae67a6dd3d7d3c5cc9e012045abc84523"
        },
        "date": 1794906446701,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119735860,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170217069,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36238096,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34150930,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47068,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422055,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26966516,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29102836,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12531721,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "512c28503fe99e5f410a2392e15ffa00d48320bf",
          "message": "Make --sort=date default, insteaad of --sort=original.\n\n--sort=original is useful only when user want to track down per-file\ninconsistency.\nOTOH --sort=date should be the default choice given most of the users \nbenefit from the option.\n\nThis is breaking change.",
          "timestamp": "2026-11-17T12:50:54+01:00",
          "tree_id": "c499425bf83615bf66b7bfa631c382e6913168a7",
          "url": "https://github.com/xkikeg/okane/commit/512c28503fe99e5f410a2392e15ffa00d48320bf"
        },
        "date": 1794916385510,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119735196,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170203321,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36229145,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34159273,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47045,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10427866,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26961204,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29102689,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12532589,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "d9a84a1ff13676cc011b753001308dd9525737e7",
          "message": "chore: cargo update\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-17T14:08:55+01:00",
          "tree_id": "e95979281907b0c57d30427ee3987e326857fb56",
          "url": "https://github.com/xkikeg/okane/commit/d9a84a1ff13676cc011b753001308dd9525737e7"
        },
        "date": 1794921075548,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119735148,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170130172,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36226314,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34151374,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47145,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10421669,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26967282,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29097210,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12532116,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "c7b260b70a4dc0e037cf40b18d3c0becfb45efe6",
          "message": "ci: allow unmaintained chrono in cargo-deny\n\nRUSTSEC-2026-0543 marks chrono as unmaintained, which fails cargo-deny.\nIgnore it until chrono is replaced by jiff.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-17T20:27:44+01:00",
          "tree_id": "cafa5a1572a6c12e5ec36200e347e15379749013",
          "url": "https://github.com/xkikeg/okane/commit/c7b260b70a4dc0e037cf40b18d3c0becfb45efe6"
        },
        "date": 1794943806618,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119736168,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170126889,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36226784,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34176459,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 46889,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10423693,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26970143,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29102000,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12531590,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "707b907982880b8b177360da20aa84d679027ef2",
          "message": "build(deps): bump taiki-e/install-action from 2.90.3 to 2.90.5\n\nBumps [taiki-e/install-action](https://github.com/taiki-e/install-action) from 2.90.3 to 2.90.5.\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/cfdb7ed4ccc7c7dce37759eae89dc5674b469b39...ab49d3c64680143e184118bed66a46419fc15519)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.90.5\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-11-18T11:12:34+01:00",
          "tree_id": "a89986dc0b51dd695b5927fa5f78af625ce25b6f",
          "url": "https://github.com/xkikeg/okane/commit/707b907982880b8b177360da20aa84d679027ef2"
        },
        "date": 1794997140929,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119734152,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170136795,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36226862,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34185599,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47020,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422567,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26967405,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29100198,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12532009,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "851e63c78bbc9c438cbdc7eec491706eec09d3de",
          "message": "chore: Upgrade dependencies.",
          "timestamp": "2026-11-25T22:11:35+01:00",
          "tree_id": "9d3bb01ffb14243f7f68c0e553747dd4c3496714",
          "url": "https://github.com/xkikeg/okane/commit/851e63c78bbc9c438cbdc7eec491706eec09d3de"
        },
        "date": 1795641237370,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119734072,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170137488,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36240726,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34154627,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47052,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10421702,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26958080,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29100961,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12532350,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "fb1370e1c1263f4839910e26cb1e36f94b4258b1",
          "message": "build(deps): bump EmbarkStudios/cargo-deny-action from 2.1.1 to 2.1.3\n\nBumps [EmbarkStudios/cargo-deny-action](https://github.com/embarkstudios/cargo-deny-action) from 2.1.1 to 2.1.3.\n- [Release notes](https://github.com/embarkstudios/cargo-deny-action/releases)\n- [Commits](https://github.com/embarkstudios/cargo-deny-action/compare/3c6349835b2b7b196a839186cb8b78e02f7b5f25...17aeb3c839e42274e2b8adf721c8c65edfdc74dd)\n\n---\nupdated-dependencies:\n- dependency-name: EmbarkStudios/cargo-deny-action\n  dependency-version: 2.1.3\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-11-25T22:17:58+01:00",
          "tree_id": "2075ce2879c9d256e3fbdac459594b837ff6c8e1",
          "url": "https://github.com/xkikeg/okane/commit/fb1370e1c1263f4839910e26cb1e36f94b4258b1"
        },
        "date": 1795641570718,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119736084,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170126303,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36227496,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34152118,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47113,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422119,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26962515,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29096005,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12531972,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "d7abb01fa2041d8141e9a8e5ade1570730840bbf",
          "message": "build(deps): bump taiki-e/install-action from 2.90.5 to 2.90.8\n\nBumps [taiki-e/install-action](https://github.com/taiki-e/install-action) from 2.90.5 to 2.90.8.\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/ab49d3c64680143e184118bed66a46419fc15519...fe3acb53a98b62c772db35de75ce0e4595e7ca8c)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.90.8\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-11-26T02:17:01+01:00",
          "tree_id": "13fd5a24d2bca932ecaf1e337d8e1522c745264f",
          "url": "https://github.com/xkikeg/okane/commit/d7abb01fa2041d8141e9a8e5ade1570730840bbf"
        },
        "date": 1795655891490,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119735956,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170127171,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36229626,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34154677,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 46953,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422310,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26960445,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29097615,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12532093,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "0fcafc189db5eb3a84ad98a2a56491887b119cd4",
          "message": "build(deps): bump EmbarkStudios/cargo-deny-action from 2.1.3 to 2.1.5\n\nBumps [EmbarkStudios/cargo-deny-action](https://github.com/embarkstudios/cargo-deny-action) from 2.1.3 to 2.1.5.\n- [Release notes](https://github.com/embarkstudios/cargo-deny-action/releases)\n- [Commits](https://github.com/embarkstudios/cargo-deny-action/compare/17aeb3c839e42274e2b8adf721c8c65edfdc74dd...bb119f768ea239e765aeaef5769558d4f21213aa)\n\n---\nupdated-dependencies:\n- dependency-name: EmbarkStudios/cargo-deny-action\n  dependency-version: 2.1.5\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-02T13:39:58+01:00",
          "tree_id": "c93bd3ccb0df8352f5340c29d7e5cb1056b68c74",
          "url": "https://github.com/xkikeg/okane/commit/0fcafc189db5eb3a84ad98a2a56491887b119cd4"
        },
        "date": 1796215342562,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119735084,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170134993,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36219100,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34157927,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47084,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10421860,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26967742,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29099219,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12532110,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "e7d733379957cb40aae422d8cae3cdb2727b2caf",
          "message": "build(deps): bump ansi-to-tui from 8.0.1 to 9.0.0\n\nBumps [ansi-to-tui](https://github.com/ratatui/ansi-to-tui) from 8.0.1 to 9.0.0.\n- [Release notes](https://github.com/ratatui/ansi-to-tui/releases)\n- [Changelog](https://github.com/ratatui/ansi-to-tui/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/ratatui/ansi-to-tui/compare/v8.0.1...v9.0.0)\n\n---\nupdated-dependencies:\n- dependency-name: ansi-to-tui\n  dependency-version: 9.0.0\n  dependency-type: direct:production\n  update-type: version-update:semver-major\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-02T13:40:34+01:00",
          "tree_id": "11b67b748d0cfc5f3e3c7a71653b903331a4d4d8",
          "url": "https://github.com/xkikeg/okane/commit/e7d733379957cb40aae422d8cae3cdb2727b2caf"
        },
        "date": 1796215663534,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119736531,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170119449,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36227911,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34168668,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 46975,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10421681,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26966020,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29097473,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12531727,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "695334895d1fcc133b0bbf32d2f9a7f2ecbe386f",
          "message": "build(deps): bump rstest from 0.28.0 to 0.29.0\n\nBumps [rstest](https://github.com/la10736/rstest) from 0.28.0 to 0.29.0.\n- [Release notes](https://github.com/la10736/rstest/releases)\n- [Changelog](https://github.com/la10736/rstest/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/la10736/rstest/compare/v0.28.0...v0.29.0)\n\n---\nupdated-dependencies:\n- dependency-name: rstest\n  dependency-version: 0.29.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-02T13:40:59+01:00",
          "tree_id": "134298c1adf8501d8a2301c2516bd3fcf7f9c0b3",
          "url": "https://github.com/xkikeg/okane/commit/695334895d1fcc133b0bbf32d2f9a7f2ecbe386f"
        },
        "date": 1796215767403,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119735228,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170124090,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36223155,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34153499,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47057,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422021,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26963122,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29103009,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12531794,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "18216d5d78ed125d44c021e9a0697efbe6464641",
          "message": "build(deps): bump taiki-e/install-action from 2.90.8 to 2.90.11\n\nBumps [taiki-e/install-action](https://github.com/taiki-e/install-action) from 2.90.8 to 2.90.11.\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/fe3acb53a98b62c772db35de75ce0e4595e7ca8c...073e1fd0bc889c9aee68dbaaa927cde1b5653a83)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.90.11\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-02T13:41:42+01:00",
          "tree_id": "9ea9c84b4d7cef897057528c25d4a51a15ae1a6d",
          "url": "https://github.com/xkikeg/okane/commit/18216d5d78ed125d44c021e9a0697efbe6464641"
        },
        "date": 1796215803390,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119736499,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170118846,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36242241,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34153126,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47112,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422297,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26967431,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29102729,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12531836,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "eac7a9d26697b5c01d992b553de50165eb9523fd",
          "message": "build(deps): bump gungraun from 0.20.0 to 0.20.1\n\nBumps [gungraun](https://github.com/gungraun/gungraun) from 0.20.0 to 0.20.1.\n- [Release notes](https://github.com/gungraun/gungraun/releases)\n- [Changelog](https://github.com/gungraun/gungraun/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/gungraun/gungraun/compare/v0.20.0...v0.20.1)\n\n---\nupdated-dependencies:\n- dependency-name: gungraun\n  dependency-version: 0.20.1\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-02T13:42:03+01:00",
          "tree_id": "76cd9283d375bfa0aae66358fd49b3a177821e64",
          "url": "https://github.com/xkikeg/okane/commit/eac7a9d26697b5c01d992b553de50165eb9523fd"
        },
        "date": 1796215955851,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119736100,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170119063,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36227439,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34151831,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47001,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10423944,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26962175,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29096065,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12532249,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "a1b3c4b7c43c9a390997345889016c572462de16",
          "message": "cli: read flag defaults from okane.toml config files\n\nFlags passed every time can now go in TOML config files, read from\nweakest to strongest:\n\n1. the user config, $XDG_CONFIG_HOME/okane/config.toml, falling back to\n   ~/.config/okane/config.toml, or %APPDATA%\\okane\\config.toml on\n   Windows;\n2. the nearest okane.toml, from the current directory up to home.\n\nOKANE_CONFIG reads only the given file, and the top-level --no-config\nreads none. Flags on the command line always win.\n\nEach key is a long flag name. [report] is shared by balance, register\nand ui, and each of them can override it in its own table. [register]\nadds sort, and [import] has rules and ledger. The top-level source names\nthe Ledger file. Relative paths are relative to the file setting them,\nand unknown keys are an error naming the file.\n\nThe Ledger file can now be given with -f/--file, so that balance and\nregister take account patterns only. Their positional file still works\nwhen neither --file nor source is given, with a deprecation warning.\n--conversion=historical|up-to-date picks the exchange rate date, with\n--historical and --up-to-date as its shorthands, and the config key\nconversion gives its default.\n\n`Cli::build()` takes the config, if any, and fills the clap `*Args` from\nit before turning them into the command to run.\n\nIntegration tests pass --no-config so that the config of whoever runs\nthem can't change the results.\n\nCloses #611.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-04T20:49:43+01:00",
          "tree_id": "a8db82971cac3a4cf66b54f16449f0d3db098ea1",
          "url": "https://github.com/xkikeg/okane/commit/a1b3c4b7c43c9a390997345889016c572462de16"
        },
        "date": 1796413890960,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119734460,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170133441,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36241434,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34155241,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47133,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422020,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26959494,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29100816,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12531756,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "3f75de5c6e736cadb97493d88b511cb0989af71a",
          "message": "Release 0.22.0\n\nAdds config files for flag defaults, register search in the TUI, and\nmakes `register --sort=date` the default. Also adds the missing\nCHANGELOG entry for the --sort default change.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-07T19:32:44+01:00",
          "tree_id": "0f42f1d271d567bbc985a8b97c57ec130af4bb52",
          "url": "https://github.com/xkikeg/okane/commit/3f75de5c6e736cadb97493d88b511cb0989af71a"
        },
        "date": 1796668485092,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119736504,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170124236,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36222271,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34154617,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 46951,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10421830,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26961730,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29095483,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12531933,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "ccf27016cec5d177225cf62866f81c9f49fff242",
          "message": "chore: cargo update\n\nAll direct dependencies are already on their latest major version, so\nthis only refreshes Cargo.lock within the existing requirements.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-07T19:43:12+01:00",
          "tree_id": "d81476d9468c08af256f18caed07df2ee99f74c9",
          "url": "https://github.com/xkikeg/okane/commit/ccf27016cec5d177225cf62866f81c9f49fff242"
        },
        "date": 1796669424215,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 119735073,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 170142396,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36231017,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34148720,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47053,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422066,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26960263,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29101033,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12532175,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": false,
          "id": "c7f549fae3ba4d20ba463014874825abcc570e9b",
          "message": "parse: build dates from the parsed year, month and day\n\nprimitive::date matched the date, then parsed the matched text again\nwith chrono's strftime parser. It also tried `/` and `-` as alternatives,\nso a hyphenated date parsed its year twice.\n\nIt now reads the year once, takes either separator, and requires the\nsame one before the day. The date is built from those numbers with\nNaiveDate::from_ymd_opt. A date that doesn't exist fails with the new\nInvalidDate error, which names it (\"2024/02/30 is not a valid date\")\nwhere chrono only said \"input is out of range\".\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-08T17:14:37+01:00",
          "tree_id": "e7af81fa321be7a4f5325c4e82f28d02134196d7",
          "url": "https://github.com/xkikeg/okane/commit/c7f549fae3ba4d20ba463014874825abcc570e9b"
        },
        "date": 1796746616176,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108456068,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 158896652,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36232623,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34152546,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 46984,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422352,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26966692,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29101692,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12532236,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "6c45dbe562338a9a3543b981d60441bd4f733c40",
          "message": "build(deps): bump softprops/action-gh-release from 3.0.4 to 3.0.5\n\nBumps [softprops/action-gh-release](https://github.com/softprops/action-gh-release) from 3.0.4 to 3.0.5.\n- [Release notes](https://github.com/softprops/action-gh-release/releases)\n- [Changelog](https://github.com/softprops/action-gh-release/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/softprops/action-gh-release/compare/8a0cd651e5b2365bd640854a3fa5dfc70e4875f3...88b783939ccdbabad21b9a37510aed7fad5f2e60)\n\n---\nupdated-dependencies:\n- dependency-name: softprops/action-gh-release\n  dependency-version: 3.0.5\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-16T07:48:33+01:00",
          "tree_id": "ee79100a98e6481f8b4808770e5a364edf50728e",
          "url": "https://github.com/xkikeg/okane/commit/6c45dbe562338a9a3543b981d60441bd4f733c40"
        },
        "date": 1797403816341,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108456675,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 158864120,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36220672,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34163892,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 46967,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10423921,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26959860,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29103263,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12531636,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "04f1e51e9d8ea5dc680d431f0b59e4c3cfd9547b",
          "message": "build(deps): bump taiki-e/install-action from 2.90.11 to 2.90.15\n\nBumps [taiki-e/install-action](https://github.com/taiki-e/install-action) from 2.90.11 to 2.90.15.\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/073e1fd0bc889c9aee68dbaaa927cde1b5653a83...b4a0145386adfac90a0e85917a881f5755a52721)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.90.15\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-16T07:49:12+01:00",
          "tree_id": "a77ca3d9c0b8add60fa5691bc9e289735279391a",
          "url": "https://github.com/xkikeg/okane/commit/04f1e51e9d8ea5dc680d431f0b59e4c3cfd9547b"
        },
        "date": 1797403858360,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108456084,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 158852090,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 36228086,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 34153435,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 47248,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10422448,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 757983,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 26965478,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 29101803,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1184149,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 4838735,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 12532013,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 4838812,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "160f132917866bf51e925314f8d024abb036ed70",
          "message": "Migrate from chrono to jiff\n\nchrono is no longer actively maintained; move all date handling to jiff.\n\n- NaiveDate -> jiff::civil::Date, NaiveDateTime -> civil::DateTime.\n- The Ledger date parser builds the date with civil::Date::new instead\n  of NaiveDate::from_ymd_opt.\n- Tests use jiff::civil::date(y, m, d) instead of from_ymd_opt().unwrap()\n  and drop their local date() helpers.\n- The UI form parses dates with jiff's ISO 8601 FromStr, matching what\n  --start/--end accept on the command line.\n- Dates are displayed with jiff's strftime(\"%Y/%m/%d\").\n- camt053 DtTm keeps the local date as written, for both numeric and Z\n  offsets (civil::DateTime alone rejects Z). It still requires a time.\n- The price DB tracks the staleness of a conversion path as the date of\n  its oldest rate, in Reverse. The query date is fixed and every rate is\n  on or before it, so this orders paths as the duration since that rate\n  did, without computing a duration on every Dijkstra edge. A new test\n  checks that the fresher of two equally long paths wins.\n- bounded-static goes to 0.9 with its jiff feature, so PriceDBEntry\n  still derives ToStatic. pretty_decimal goes to 0.4, which implements\n  bounded-static 0.9's traits.\n- Import formats and Viseca dates parse with jiff's strptime, which\n  reads a two-digit year (%y) as 1969-2068, where chrono read it as\n  1970-2069.\n- Drop the cargo-deny exception for unmaintained chrono (RUSTSEC-2026-0543).\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-16T11:12:52+01:00",
          "tree_id": "dcc874f0b38b1f791887525a35acd9309dda5005",
          "url": "https://github.com/xkikeg/okane/commit/160f132917866bf51e925314f8d024abb036ed70"
        },
        "date": 1797416087094,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108476003,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 159210477,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 38249245,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 36312774,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 48732,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 11280960,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 716009,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 29300489,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 31553859,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1412174,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5138760,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13676960,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5138837,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "6ca9a895722e06edff31ec29fb7d9c4e2ae5bd59",
          "message": "build(deps): bump taiki-e/install-action from 2.90.15 to 2.91.1\n\nBumps [taiki-e/install-action](https://github.com/taiki-e/install-action) from 2.90.15 to 2.91.1.\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/b4a0145386adfac90a0e85917a881f5755a52721...062d82859d20a0f57c83c675991076a8024f2d02)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.91.1\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-16T11:13:55+01:00",
          "tree_id": "c0268ed199ce846d5400e7baf508ef61840731f3",
          "url": "https://github.com/xkikeg/okane/commit/6ca9a895722e06edff31ec29fb7d9c4e2ae5bd59"
        },
        "date": 1797416196671,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108473467,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 159192553,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 38263697,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 36316227,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 48963,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 11284731,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 716009,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 29304025,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 31557827,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1412174,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5138760,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13676634,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5138837,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "556f02034d55514f017914bf1ac0b8cb5db9c367",
          "message": "build(deps): bump softprops/action-gh-release from 3.0.5 to 3.0.6\n\nBumps [softprops/action-gh-release](https://github.com/softprops/action-gh-release) from 3.0.5 to 3.0.6.\n- [Release notes](https://github.com/softprops/action-gh-release/releases)\n- [Changelog](https://github.com/softprops/action-gh-release/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/softprops/action-gh-release/compare/88b783939ccdbabad21b9a37510aed7fad5f2e60...76df9a0d4636bcedaa4271df5a97749b18adabf5)\n\n---\nupdated-dependencies:\n- dependency-name: softprops/action-gh-release\n  dependency-version: 3.0.6\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-16T11:14:18+01:00",
          "tree_id": "4c1838e8345466e38af46a83c5a37224cfd8b8c9",
          "url": "https://github.com/xkikeg/okane/commit/556f02034d55514f017914bf1ac0b8cb5db9c367"
        },
        "date": 1797416448366,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108475260,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 159198170,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 38261909,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 36322760,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 48693,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 11280768,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 716009,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 29301876,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 31557901,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1412174,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5138760,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13677000,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5138837,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "c8ef909e06c7482916eccd847250aea906c830a6",
          "message": "core: make syntax types covariant over their lifetime\n\nSyntax types were invariant over 'i, as their decorated fields went\nthrough the Decoration::Decorated<T> GAT: rustc treats any lifetime\nbehind an associated type as invariant, even with a concrete\ndecoration. So a LedgerEntry<'static> couldn't be used where a\nLedgerEntry<'i> is expected, e.g. to compare it with a borrowed entry.\n\n- Replace the GAT with a concrete Decorated<T, Deco> wrapper holding\n  the value and a Decoration::Span. Span doesn't mention 'i, so the\n  types are covariant over 'i, and invariant only over the\n  lifetime-free Deco marker.\n- plain::Ident has Span = (), so plain values cost nothing extra.\n  tracked::Tracking has Span = TrackedSpan, and Tracked<T> is now an\n  alias of Decorated<T, Tracking>, keeping span() and new().\n- Plain values are wrapped with From (.into()) and read with\n  as_undecorated(), like tracked ones already were.\n- The AsUndecorated trait existed only so that generic code could read\n  either a bare T or a Tracked<T>. With one wrapper type left, it is\n  replaced by a Decorated::as_undecorated() method.\n- syntax::assert_covariant fails to compile if LedgerEntry stops being\n  covariant over 'i.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-16T17:23:00+01:00",
          "tree_id": "b290eb388de3bfe6a8671d4479d784ce78bafd92",
          "url": "https://github.com/xkikeg/okane/commit/c8ef909e06c7482916eccd847250aea906c830a6"
        },
        "date": 1797438276309,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108472569,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 159235506,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 38251492,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 36327844,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 49261,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 11282546,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 716009,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 29300541,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 31555732,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1412174,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5138760,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13676910,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5138837,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "0ca0a638bc11187141391ba437e739524aa3b272",
          "message": "build(deps): bump dtolnay/rust-toolchain\n\nBumps [dtolnay/rust-toolchain](https://github.com/dtolnay/rust-toolchain) from 683b588c487a69d01f6c6ddf40f036ff682cc2c8 to d915a31d3cb64096b97269d1c7dd6373c82e7d31.\n- [Release notes](https://github.com/dtolnay/rust-toolchain/releases)\n- [Commits](https://github.com/dtolnay/rust-toolchain/compare/683b588c487a69d01f6c6ddf40f036ff682cc2c8...d915a31d3cb64096b97269d1c7dd6373c82e7d31)\n\n---\nupdated-dependencies:\n- dependency-name: dtolnay/rust-toolchain\n  dependency-version: d915a31d3cb64096b97269d1c7dd6373c82e7d31\n  dependency-type: direct:production\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-16T20:29:40+01:00",
          "tree_id": "f97ff4c05931c6d80404629b40309acd235cc772",
          "url": "https://github.com/xkikeg/okane/commit/0ca0a638bc11187141391ba437e739524aa3b272"
        },
        "date": 1797449514944,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108473403,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 159197192,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 38253190,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 36307152,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 48964,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 11285190,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 716009,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 29292111,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 31560315,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1412174,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5138760,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13677298,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5138837,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "4141b22ab968ec7fc3e2527a1296ec8129e91cb2",
          "message": "ci: check PR benchmarks by instruction count first\n\nThe wall-time bench compares a PR against main's latest result on\ngh-pages, which usually ran on a runner with another CPU, so most of its\nalerts were the machine rather than the change (issue 625). Benchmarking\nthe base commit on the same runner (#626) fixes that, but doubles the\nlongest PR job to ~30 minutes.\n\nThe gungraun bench already runs the base commit on the same runner, in\n~3 minutes, and its instruction counts moved by less than 1% in PRs that\ndon't touch the report code. So PRs run it first, with a limit of +5%\ninstructions per bench. Within it, that is the whole check.\n\nBeyond it, what matters is whether the PR got slower, so a new\nwall-time job runs #626's comparison: the wall-time bench on the base\ncommit and on the PR on one runner, failing beyond 150%. The `bench`\nlabel runs it too, for changes gungraun's benches don't cover.\n\nci.yml's wall-time bench runs only on pushes to main now, to keep its\nhistory on gh-pages. It no longer fails anything, and comments only\nbeyond 300%, as the runner alone can account for 1.7x. Without it, CI no\nlonger needs to write to pull requests.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-17T08:37:38+01:00",
          "tree_id": "345d8cee487407098b09647f555ddf90eee64416",
          "url": "https://github.com/xkikeg/okane/commit/4141b22ab968ec7fc3e2527a1296ec8129e91cb2"
        },
        "date": 1797493173372,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108475667,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 159241677,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 38259240,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 36309374,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 49322,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 11282090,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 716009,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 29292164,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 31551468,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1412174,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5138760,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13676656,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5138837,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "d007606106803d869d1852d7d22b677d837dc291",
          "message": "build(deps): bump chrono from 0.4.45 to 0.4.46\n\nBumps [chrono](https://github.com/chronotope/chrono) from 0.4.45 to 0.4.46.\n- [Release notes](https://github.com/chronotope/chrono/releases)\n- [Changelog](https://github.com/chronotope/chrono/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/chronotope/chrono/commits)\n\n---\nupdated-dependencies:\n- dependency-name: chrono\n  dependency-version: 0.4.46\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-17T08:44:31+01:00",
          "tree_id": "3c01098000b189ef0ddbaadef27aba805082d3b8",
          "url": "https://github.com/xkikeg/okane/commit/d007606106803d869d1852d7d22b677d837dc291"
        },
        "date": 1797493567339,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108472420,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 159196992,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 38270494,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 36314169,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 49135,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 11280989,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 716009,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 29294576,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 31560961,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1412174,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5138760,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13676557,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5138837,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "7229a58f20c83a1c7873b9ae9bcb0c1cfc9ed719",
          "message": "build(deps): bump serde from 1.0.229 to 1.0.230\n\nBumps [serde](https://github.com/serde-rs/serde) from 1.0.229 to 1.0.230.\n- [Release notes](https://github.com/serde-rs/serde/releases)\n- [Commits](https://github.com/serde-rs/serde/compare/v1.0.229...v1.0.230)\n\n---\nupdated-dependencies:\n- dependency-name: serde\n  dependency-version: 1.0.230\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-17T08:48:25+01:00",
          "tree_id": "7e068e6aa0151200f655395780ad1b8dc625d10b",
          "url": "https://github.com/xkikeg/okane/commit/7229a58f20c83a1c7873b9ae9bcb0c1cfc9ed719"
        },
        "date": 1797493821897,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108476081,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 159197301,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 38258397,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 36308956,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 49588,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 11281579,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 716009,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 29301839,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 31558938,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1412174,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5138760,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13676951,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5138837,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "b0fdcdc832956cfe5f5e8064445c0cbf204be98c",
          "message": "chore: updated serde dependency.",
          "timestamp": "2026-12-17T08:48:59+01:00",
          "tree_id": "983f1dde4a966ece088c07d302afbe3120810a5b",
          "url": "https://github.com/xkikeg/okane/commit/b0fdcdc832956cfe5f5e8064445c0cbf204be98c"
        },
        "date": 1797493914215,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108475388,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 159214138,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 38251686,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 36315451,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 49005,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 11281211,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 716009,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 29302466,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 31558710,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1412174,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5138760,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13676751,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5138837,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "b8f305154203f2f4daf070ef9e70e30b439776b8",
          "message": "core: drop bounded-static dependency\n\nbounded-static was only used by a single test helper in load.rs, which\nconverted loaded entries into LedgerEntry<'static> so they could be\ncollected and compared. All the to_static() methods on the generic AST\ntypes were #[cfg(test)] already.\n\nRewrite the helper to compare inside the loader callback instead.\nLedgerEntry<'i, Deco> is invariant over 'i because of the Decoration GAT\nprojection, so a LedgerEntry<'static> can't be compared with the\ncallback's entry directly. Make the expected-entry parser generic over\nthe input lifetime and re-parse it inside the callback so both sides\nshare the same lifetime and the regular PartialEq works.\n\nThis removes the ToBoundedStatic impls from the public syntax types of\nokane-core, and drops the bounded-static feature from pretty_decimal.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-17T13:20:19+01:00",
          "tree_id": "59c3ff16b4338543dd751a6de78f2cb7b3268eb8",
          "url": "https://github.com/xkikeg/okane/commit/b8f305154203f2f4daf070ef9e70e30b439776b8"
        },
        "date": 1797510109088,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108476285,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 159223198,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 38253723,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 36306999,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 49095,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 11281055,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 716009,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 29291378,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 31561102,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1412174,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5138760,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13676862,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5138837,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "64d48f52d9cc8a33cc8b58e0ba2bc39a6cd3c81e",
          "message": "build(deps): bump softprops/action-gh-release from 3.0.6 to 3.1.0\n\nBumps [softprops/action-gh-release](https://github.com/softprops/action-gh-release) from 3.0.6 to 3.1.0.\n- [Release notes](https://github.com/softprops/action-gh-release/releases)\n- [Changelog](https://github.com/softprops/action-gh-release/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/softprops/action-gh-release/compare/76df9a0d4636bcedaa4271df5a97749b18adabf5...b8fc24e13ab96efed5a0dd7ec0e96411a26065e3)\n\n---\nupdated-dependencies:\n- dependency-name: softprops/action-gh-release\n  dependency-version: 3.1.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-27T22:06:30+02:00",
          "tree_id": "f3a1265bdf5bb286db9a2d5dac9dbda0f495464e",
          "url": "https://github.com/xkikeg/okane/commit/64d48f52d9cc8a33cc8b58e0ba2bc39a6cd3c81e"
        },
        "date": 1798402142636,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108445852,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 157761454,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 37530040,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 35585248,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 48547,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 11152817,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 712975,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28539659,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30803068,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1400112,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5078698,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13636803,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5078775,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "f0f2de1f305692239ce4478d8873badb704693e2",
          "message": "build(deps): bump taiki-e/install-action from 2.91.1 to 2.91.5\n\nBumps [taiki-e/install-action](https://github.com/taiki-e/install-action) from 2.91.1 to 2.91.5.\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/062d82859d20a0f57c83c675991076a8024f2d02...8ec25d6ca4de8cb6c8261af8377a9b9bab4fa112)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.91.5\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-27T22:07:34+02:00",
          "tree_id": "4e498c56c85db4fc028ab7652336e943de95c007",
          "url": "https://github.com/xkikeg/okane/commit/f0f2de1f305692239ce4478d8873badb704693e2"
        },
        "date": 1798402252851,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108441913,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 157761984,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 37536051,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 35584546,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 48402,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 11152396,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 712975,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28546343,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30797330,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1400112,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5078698,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13636362,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5078775,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "143864970+tsaianann@users.noreply.github.com",
            "name": "tsaianann",
            "username": "tsaianann"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2102f06b19622e651325e01c0a3d5de2f01c283a",
          "message": "report: reject commodity format with a different commodity (#679)\n\n* report: reject commodity format with a different commodity\n\nFixes #234\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>\n\n* report: reject commodity format without commodity\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 5.6 <noreply@anthropic.com>",
          "timestamp": "2026-12-28T11:02:58+01:00",
          "tree_id": "1ba1e2c76bfbf429c2404d2c6ac0e641e7a6d336",
          "url": "https://github.com/xkikeg/okane/commit/2102f06b19622e651325e01c0a3d5de2f01c283a"
        },
        "date": 1798452271773,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108445282,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 157824899,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 37535845,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 35582898,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 48424,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 11153141,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 712975,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28549646,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30801414,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1400112,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5078698,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13636718,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5078775,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "77ff73a149b68e951cea5b80a5a9b8762d734622",
          "message": "report: drop zero entries from Amount\n\nAmount kept a zero entry for every commodity that summed to zero, so\n`(10 USD - 10 USD + 5 EUR)` stayed as `(0 USD + 5 EUR)`. That made the\nregister running total list every commodity seen so far, and let\ncheck_balance take the zero as one side of an exchange rate and panic\nwith division by zero.\n\nAmount now never holds a zero value: addition, subtraction, rounding,\nmultiplication and division drop it. The distinction between `0 USD`\nand `0` that the zeros used to carry matters only for expressions, as\nin balance assertion `= 0 USD`, so Evaluated gets a Single variant\nwhich keeps the commodity of single-commodity arithmetic even at zero.\n\nAmount::is_absolute_zero and Amount::remove_zero_entries are removed.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-28T17:56:36+02:00",
          "tree_id": "30a533c313fd2c267b0206c285a6f979aaaba8d1",
          "url": "https://github.com/xkikeg/okane/commit/77ff73a149b68e951cea5b80a5a9b8762d734622"
        },
        "date": 1798473506412,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108444658,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 148834630,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35608247,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33671687,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45343,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10879671,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28078640,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30343307,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13755977,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "143864970+tsaianann@users.noreply.github.com",
            "name": "tsaianann",
            "username": "tsaianann"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "e4ef8f6ea5caab99ac3eb0878c408f97019dd8d2",
          "message": "cli: import CSV files without a header row\n\nThe CSV importer always read the first row as the header, so a file\nwithout one silently lost its first transaction, even when all fields\nare given by column number.\n\nAdd `format.has_header` to the import config. It defaults to true, as\nnumbered fields are also used for files with a header, so we can't tell\nfrom the fields. With false, labels in `format.fields` are an error, as\nthere is nothing to look them up in.\n\nCloses #239.\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>",
          "timestamp": "2026-12-29T10:39:41+02:00",
          "tree_id": "1b1d9c4e157b007c2af348fb063b0f0f5d30fbeb",
          "url": "https://github.com/xkikeg/okane/commit/e4ef8f6ea5caab99ac3eb0878c408f97019dd8d2"
        },
        "date": 1798533670449,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108445721,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 148769421,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35619535,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33673769,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45382,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10877648,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28087323,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30346063,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13756402,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "143864970+tsaianann@users.noreply.github.com",
            "name": "tsaianann",
            "username": "tsaianann"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "23f9feae04a230239f847e5fa68ebee323b7b7f6",
          "message": "parse: accept only bare amount as lot price\n\nThe parser accepted an expression as the lot price, such as\n`-10 FOOBAR {(1000.00/10 USD)} @ 110 USD`, but Ledger rejects it.\ndoc/syntax.md already described the lot price as amount-expr only.\n\nParse the lot price with expr::amount, and tell that expression is not\nsupported yet otherwise. It needs cut_err, as the posting amount is\noptional and its error was replaced with the one on the metadata section.\n\nCloses #143.\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>",
          "timestamp": "2026-12-29T10:57:35+01:00",
          "tree_id": "54fa2fe1fca61ce1355009b6a49273523de4ba48",
          "url": "https://github.com/xkikeg/okane/commit/23f9feae04a230239f847e5fa68ebee323b7b7f6"
        },
        "date": 1798538330776,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 108442122,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 148763784,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35617407,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33665123,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45146,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10877981,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28082485,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30344746,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13756492,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": false,
          "id": "1846b13a3518400a509434433c41c760cfcc568a",
          "message": "parse: report where a posting is wrong\n\nopt() around the posting amount discarded its error, so any mistake in\nthe amount, lot, cost or balance was reported as an invalid metadata\nsection. Decide if the amount exists by lookahead, and use cut_err after\n`=`, `@` and `@@`.\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>",
          "timestamp": "2026-12-29T19:14:04+01:00",
          "tree_id": "05c3fa466a88543d0b47ee3d8f84cf8ce1f9134b",
          "url": "https://github.com/xkikeg/okane/commit/1846b13a3518400a509434433c41c760cfcc568a"
        },
        "date": 1798568140446,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 112493297,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 152817794,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35615679,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33665491,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45014,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10882328,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28103400,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30348865,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13756105,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "361f0e6bab9ce2801010a8ffb906876dd36e5a5b",
          "message": "parse: point at the invalid line of account and commodity directives\n\nrepeat() finished the directive before the invalid line, which was then\nreported as an unknown directive.\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>",
          "timestamp": "2026-12-29T21:46:51+01:00",
          "tree_id": "a197f806613e7339b7a6ca01971bdf8038ae419d",
          "url": "https://github.com/xkikeg/okane/commit/361f0e6bab9ce2801010a8ffb906876dd36e5a5b"
        },
        "date": 1798577291954,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 112503532,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 152829930,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35627788,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33664655,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45411,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10878122,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28089341,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30351057,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13755924,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "a3d6d15a882722ed7aa7725da4cde47b8d4f2524",
          "message": "parse: accept a transaction without a newline at the end of file\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>",
          "timestamp": "2026-12-30T09:10:13+01:00",
          "tree_id": "64a813fb152a8b436ff834b938b8599d9d774b0e",
          "url": "https://github.com/xkikeg/okane/commit/a3d6d15a882722ed7aa7725da4cde47b8d4f2524"
        },
        "date": 1798618324659,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 114333209,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 154660982,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35614593,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33677432,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45080,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10877933,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28079300,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30351871,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13756505,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "143864970+tsaianann@users.noreply.github.com",
            "name": "tsaianann",
            "username": "tsaianann"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "32a74e21d2d8f69987a7b5328938a3a0fae19341",
          "message": "report: point at the alias on occupied alias error\n\nWhen an alias in account or commodity directive was already registered,\nthe error marked the whole directive with \"error occured\", so it was not\nclear which line was wrong.\n\n- AccountDetail::Alias and CommodityDetail::Alias are now Decorated, so\n  the declarations and their details take the Decoration parameter, as\n  Transaction does.\n- The alias span doesn't cover trailing spaces.\n- BookKeepError::InvalidAccountAlias and InvalidCommodityAlias carry the\n  span, and have their own label.\n- report::accounts loads tracked entries, as it shares process_account.\n\nUnbalancedPostings still uses the generic label.\n\nRefs #189.\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>",
          "timestamp": "2026-12-30T09:31:54+01:00",
          "tree_id": "f6853c8e786d09379ce78a5bddcf4cac7f6773a1",
          "url": "https://github.com/xkikeg/okane/commit/32a74e21d2d8f69987a7b5328938a3a0fae19341"
        },
        "date": 1798619590685,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 114342574,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 154671708,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35606519,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33671363,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45157,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10878111,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28088571,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30349829,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13756355,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "9f802743c8ffe5920a88f4b17398781f0d32a7dc",
          "message": "parse: use rstest for the alias span test\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>",
          "timestamp": "2026-12-30T10:00:00+01:00",
          "tree_id": "54a0a696f3d4423cbfb4478b18727e2ec915c860",
          "url": "https://github.com/xkikeg/okane/commit/9f802743c8ffe5920a88f4b17398781f0d32a7dc"
        },
        "date": 1798621306613,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 114344425,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 154667721,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35619367,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33666043,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45262,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10878030,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28080144,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30347555,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13755934,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "76e82d63b9f5c145d1b448e7174aa93e849cd816",
          "message": "parse: fix the trace id of posting_account\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>",
          "timestamp": "2026-12-30T10:00:34+01:00",
          "tree_id": "157b0717ccac34f258d12fd398228b4f3e441e82",
          "url": "https://github.com/xkikeg/okane/commit/76e82d63b9f5c145d1b448e7174aa93e849cd816"
        },
        "date": 1798621340161,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 114342034,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 154722252,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35617269,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33677250,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45207,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10877698,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28086833,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30351509,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13756333,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "e4ea878adad40e33787adbd1aa19914bc131e535",
          "message": "build(deps): bump quick-xml from 0.42.0 to 0.43.0\n\nBumps [quick-xml](https://github.com/tafia/quick-xml) from 0.42.0 to 0.43.0.\n- [Release notes](https://github.com/tafia/quick-xml/releases)\n- [Changelog](https://github.com/tafia/quick-xml/blob/master/Changelog.md)\n- [Commits](https://github.com/tafia/quick-xml/compare/v0.42.0...v0.43.0)\n\n---\nupdated-dependencies:\n- dependency-name: quick-xml\n  dependency-version: 0.43.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-30T17:51:22+01:00",
          "tree_id": "2eddc959e05772101e0728851ea93815a5912a13",
          "url": "https://github.com/xkikeg/okane/commit/e4ea878adad40e33787adbd1aa19914bc131e535"
        },
        "date": 1798649627804,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 114344522,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 154671766,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35617872,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33671787,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 44926,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10877966,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28088498,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30353264,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13755840,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "143864970+tsaianann@users.noreply.github.com",
            "name": "tsaianann",
            "username": "tsaianann"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "39d5cfa6e78fa1b111637e61f4d9f57896b2a387",
          "message": "cli: convert at the day before --end when --today isn't given\n\nWith the up-to-date conversion (the default), -X converts at the rate of\n--today, which is unrelated to --end. So the balances at a past date were\nvalued at today's rates, unless --today was given as well. That's easy to\nmiss, because the output looks right.\n\nWhen --end is given without --today, convert at the day before --end, as\n--end is exclusive. --today still overrides it. --current ends the report\non the day after today, so it keeps converting at today, and\n--conversion=historical doesn't use either date.\n\nThe date is picked when the query is built, not at startup: in the TUI\n--end can be changed in the `.` form, and a session can last for days.\nSo the options keep --today as given, and take the current date as an\nargument.\n\nCloses #675.\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>",
          "timestamp": "2026-12-30T18:03:13+01:00",
          "tree_id": "f54f0f409298c1bd6ae8f2e476cf0df0ab3f85e2",
          "url": "https://github.com/xkikeg/okane/commit/39d5cfa6e78fa1b111637e61f4d9f57896b2a387"
        },
        "date": 1798650287408,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 114345142,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 154673354,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35611026,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33666315,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45645,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10877999,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28091643,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30344649,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13756278,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "91bbbfce8a3266aa3f66933ac7e2ef804b0a6ad7",
          "message": "load: move file system code to load::fs\n\nThe module is private, so it seals FileSystem without the extra sealed\nmodule.\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>",
          "timestamp": "2026-12-31T23:17:35+01:00",
          "tree_id": "b20a6bfc19aebbb9c32f38aaaa29697924721b91",
          "url": "https://github.com/xkikeg/okane/commit/91bbbfce8a3266aa3f66933ac7e2ef804b0a6ad7"
        },
        "date": 1798755553163,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 114344874,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 154665301,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35617472,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33667281,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 44982,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10878148,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28079046,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30352163,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13756092,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "78d2f766b72836fd43e049759acd2aadc2ceff96",
          "message": "load: address review comments on include cycle\n\n* Rename load_file() to load_file_utf8().\n* Expect a canonicalized path in load_file_utf8(), so that\n  FakeFileSystem doesn't canonicalize it again.\n* Join the writer threads in the named pipe test.\n* Share the tempfile version in the workspace.\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>",
          "timestamp": "2026-12-31T23:25:13+01:00",
          "tree_id": "ce930207119bda9955efc404535a93c20fd30cd1",
          "url": "https://github.com/xkikeg/okane/commit/78d2f766b72836fd43e049759acd2aadc2ceff96"
        },
        "date": 1798756017317,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 114414843,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 154729014,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35607061,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33671419,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45455,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10877490,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28089677,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30346170,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13756429,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "cbeb94cc0a44bcbe4c2a6b2bf71e67088b42adea",
          "message": "build(deps): bump taiki-e/install-action from 2.91.5 to 2.91.10\n\nBumps [taiki-e/install-action](https://github.com/taiki-e/install-action) from 2.91.5 to 2.91.10.\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/8ec25d6ca4de8cb6c8261af8377a9b9bab4fa112...fa9a24974447b01f323a039fb99616ba813a2037)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.91.10\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-31T23:25:30+01:00",
          "tree_id": "e3e63fc51ff49679f418c9c0907aef8c20f75657",
          "url": "https://github.com/xkikeg/okane/commit/cbeb94cc0a44bcbe4c2a6b2bf71e67088b42adea"
        },
        "date": 1798756068254,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 114413530,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 154732496,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35610175,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33664544,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45350,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10877628,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28088953,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30344916,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13756552,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "e2417431d6f64d9a16b95c7180942e07dc1c50d8",
          "message": "build(deps): bump codecov/codecov-action from 7.1.1 to 7.2.0\n\nBumps [codecov/codecov-action](https://github.com/codecov/codecov-action) from 7.1.1 to 7.2.0.\n- [Release notes](https://github.com/codecov/codecov-action/releases)\n- [Changelog](https://github.com/codecov/codecov-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/codecov/codecov-action/compare/303a32d7a59b442fa8d48b6a1cc6825c09c847a5...84b928902c8a96b3233d9019a0c1384c2a593d32)\n\n---\nupdated-dependencies:\n- dependency-name: codecov/codecov-action\n  dependency-version: 7.2.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2026-12-31T23:25:50+01:00",
          "tree_id": "ca035d8747d27b3afac5c493fd898d9ada2db013",
          "url": "https://github.com/xkikeg/okane/commit/e2417431d6f64d9a16b95c7180942e07dc1c50d8"
        },
        "date": 1798756125646,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 114416298,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 154760838,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35615222,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33670750,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45080,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10877464,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28091174,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30347557,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13756320,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "4d51b74aa0aaf5a8777b6bcc70f04ad057baaa18",
          "message": "report: rename today of UpToDate conversion to as_of\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>",
          "timestamp": "2027-01-01T00:36:52+01:00",
          "tree_id": "49c103927b6504b819fab80d83367aee2ffd86c3",
          "url": "https://github.com/xkikeg/okane/commit/4d51b74aa0aaf5a8777b6bcc70f04ad057baaa18"
        },
        "date": 1798760330957,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 114414197,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 154727590,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35614072,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33665938,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45549,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10878144,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28092140,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30349585,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13756241,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "351d2f54f1272d0835056971c784ff68b43eb54e",
          "message": "build(deps): bump softprops/action-gh-release from 3.1.0 to 3.1.1\n\nBumps [softprops/action-gh-release](https://github.com/softprops/action-gh-release) from 3.1.0 to 3.1.1.\n- [Release notes](https://github.com/softprops/action-gh-release/releases)\n- [Changelog](https://github.com/softprops/action-gh-release/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/softprops/action-gh-release/compare/b8fc24e13ab96efed5a0dd7ec0e96411a26065e3...4b16ca36ffa01f3b44351ceb81325d21f48602d5)\n\n---\nupdated-dependencies:\n- dependency-name: softprops/action-gh-release\n  dependency-version: 3.1.1\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>",
          "timestamp": "2027-01-01T13:24:15+01:00",
          "tree_id": "cdf7383f85a1568e18f2910b3ac483e95df6e370",
          "url": "https://github.com/xkikeg/okane/commit/351d2f54f1272d0835056971c784ff68b43eb54e"
        },
        "date": 1798806357318,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 114413626,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 154749716,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35608196,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33673138,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 44958,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10877839,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28090781,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30351407,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13756035,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "committer": {
            "email": "kikeg@kikeg.com",
            "name": "kikeg",
            "username": "xkikeg"
          },
          "distinct": true,
          "id": "42b0efb1f98cdba7dac8c04d28955bdf5669c253",
          "message": "release: stop shipping x86_64 macOS binary\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>",
          "timestamp": "2027-01-01T13:31:58+01:00",
          "tree_id": "faaf6dc9c318428dfe1662f293bab00105a02ab5",
          "url": "https://github.com/xkikeg/okane/commit/42b0efb1f98cdba7dac8c04d28955bdf5669c253"
        },
        "date": 1798806816067,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "load_process::load_on_memory/small",
            "value": 114414133,
            "unit": "instructions"
          },
          {
            "name": "load_process::process/small",
            "value": 154731427,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical",
            "value": 35614728,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_historical_pricedb",
            "value": 33666265,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/conversion_up_to_date",
            "value": 45349,
            "unit": "instructions"
          },
          {
            "name": "query_balance::balance/date_range_middle20",
            "value": 10878280,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/account_filter",
            "value": 718926,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical",
            "value": 28086788,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/conversion_historical_pricedb",
            "value": 30352009,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/date_range_middle20",
            "value": 1424551,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/default",
            "value": 5198995,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_cold",
            "value": 13756352,
            "unit": "instructions"
          },
          {
            "name": "query_register::register/sort_date_warm",
            "value": 5198280,
            "unit": "instructions"
          }
        ]
      }
    ]
  }
}