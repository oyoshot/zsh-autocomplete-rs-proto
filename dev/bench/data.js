window.BENCHMARK_DATA = {
  "lastUpdate": 1795948770045,
  "repoUrl": "https://github.com/oyoshot/zsh-autocomplete-rs-proto",
  "entries": {
    "Benchmark": [
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2310f0ef3f95a290e4e7c1a5935b0cdbc7aa3360",
          "message": "Merge pull request #1 from oyoshot/ci/setup-github-actions\n\nci: add GitHub Actions workflows and dependabot config",
          "timestamp": "2026-03-20T21:38:26+09:00",
          "tree_id": "bf4b235e2fca6de4d6844ee453b5019cf7fa17ba",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/2310f0ef3f95a290e4e7c1a5935b0cdbc7aa3360"
        },
        "date": 1774010764144,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9395,
            "range": "± 1220",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 92633,
            "range": "± 2360",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1121465,
            "range": "± 63691",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 222504,
            "range": "± 2351",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 124156,
            "range": "± 3030",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 96480,
            "range": "± 5081",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 25240,
            "range": "± 386",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/typo",
            "value": 39215,
            "range": "± 722",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 196631,
            "range": "± 869",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21637,
            "range": "± 123",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/identical",
            "value": 322,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/transposition",
            "value": 159,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/substitution",
            "value": 319,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/long_strings",
            "value": 2398,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/different_len",
            "value": 227,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 96,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 98,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 93,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 101,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 94,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 57,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 77,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 74,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 138,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 863,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7550,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 773,
            "range": "± 6",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "36abc8447a805e5481fba8326eac875f3c08e116",
          "message": "feat(theme): add [theme] config for popup color customization (#5)\n\n* docs(roadmap): update development phases and clarify scope\n\n- mark Phase 1 as completed\n- move smart insertion and UX work into Phase 2\n- defer async completion to Phase 3 and polish to Phase 4\n- declare history search and recent directory features out of scope\n\n* feat(theme): add [theme] config section for popup color customization\n\nAdd ANSI color defaults with config.toml override support for 6 styling\npoints: border, selected-fg/bg, description, filter, and candidate.\nDefaults preserve current appearance; invalid values gracefully fallback.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(ui): extract render_popup helper and reduce theme boilerplate\n\n- Extract shared popup rendering from draw()/draw_popup_only() into\n  render_popup(), eliminating ~170 lines of duplicated code.\n- Add print_colored() helper for the repeated color-or-plain pattern.\n- Make ThemeRaw and Config.theme_raw private (implementation detail).\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(config): tighten visibility of ThemeRaw fields and parse_color\n\n- Remove pub from ThemeRaw fields (struct is already private)\n- Narrow parse_color from pub to pub(crate)\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-20T23:33:53+09:00",
          "tree_id": "c801671eb1d88172f4564c183c5384495b240ab1",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/36abc8447a805e5481fba8326eac875f3c08e116"
        },
        "date": 1774017698857,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9528,
            "range": "± 654",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 90587,
            "range": "± 542",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1109433,
            "range": "± 137754",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 223237,
            "range": "± 3311",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 115180,
            "range": "± 1300",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 94822,
            "range": "± 464",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 25119,
            "range": "± 106",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/typo",
            "value": 39954,
            "range": "± 290",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 188226,
            "range": "± 2704",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21247,
            "range": "± 198",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/identical",
            "value": 315,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/transposition",
            "value": 159,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/substitution",
            "value": 317,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/long_strings",
            "value": 2365,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/different_len",
            "value": 225,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 92,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 96,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 92,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 91,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 98,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 92,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 33,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 58,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 81,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 77,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 138,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 863,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7554,
            "range": "± 52",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 774,
            "range": "± 25",
            "unit": "ns/iter"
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
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "877dd7ea3fca65f971456f35401f2930f8adb062",
          "message": "chore(deps): bump crossterm from 0.28.1 to 0.29.0 (#3)\n\nBumps [crossterm](https://github.com/crossterm-rs/crossterm) from 0.28.1 to 0.29.0.\n- [Release notes](https://github.com/crossterm-rs/crossterm/releases)\n- [Changelog](https://github.com/crossterm-rs/crossterm/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/crossterm-rs/crossterm/commits/0.29)\n\n---\nupdated-dependencies:\n- dependency-name: crossterm\n  dependency-version: 0.29.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-03-20T23:43:55+09:00",
          "tree_id": "f27038e14d86a9d7157b840183b8271147682c3c",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/877dd7ea3fca65f971456f35401f2930f8adb062"
        },
        "date": 1774018297488,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7880,
            "range": "± 98",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 91813,
            "range": "± 860",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1126244,
            "range": "± 52136",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 247270,
            "range": "± 1617",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 130303,
            "range": "± 7008",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 102598,
            "range": "± 814",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 26380,
            "range": "± 234",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/typo",
            "value": 42820,
            "range": "± 311",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 191161,
            "range": "± 8374",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 22642,
            "range": "± 1822",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/identical",
            "value": 344,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/transposition",
            "value": 211,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/substitution",
            "value": 337,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/long_strings",
            "value": 2406,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/different_len",
            "value": 261,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 95,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 99,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 94,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 93,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 100,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 93,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 58,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 78,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 74,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 849,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7498,
            "range": "± 515",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 736,
            "range": "± 6",
            "unit": "ns/iter"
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
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5f31cf05567d07449c7781413bd2edb40588012d",
          "message": "chore(deps): bump toml from 0.8.23 to 1.0.7+spec-1.1.0 (#2)\n\nBumps [toml](https://github.com/toml-rs/toml) from 0.8.23 to 1.0.7+spec-1.1.0.\n- [Commits](https://github.com/toml-rs/toml/compare/toml-v0.8.23...toml-v1.0.7)\n\n---\nupdated-dependencies:\n- dependency-name: toml\n  dependency-version: 1.0.7+spec-1.1.0\n  dependency-type: direct:production\n  update-type: version-update:semver-major\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-03-20T23:52:38+09:00",
          "tree_id": "64afb111462437c2fb116ab22bfd6d971b3ceff0",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/5f31cf05567d07449c7781413bd2edb40588012d"
        },
        "date": 1774018820226,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9646,
            "range": "± 1274",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 91929,
            "range": "± 6869",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1102791,
            "range": "± 55199",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 222670,
            "range": "± 2266",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 117021,
            "range": "± 652",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 81828,
            "range": "± 662",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 25138,
            "range": "± 255",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/typo",
            "value": 40457,
            "range": "± 1894",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 189992,
            "range": "± 9267",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21744,
            "range": "± 212",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/identical",
            "value": 314,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/transposition",
            "value": 158,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/substitution",
            "value": 316,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/long_strings",
            "value": 2414,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/different_len",
            "value": 228,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 98,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 98,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 93,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 91,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 99,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 92,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 32,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 55,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 76,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 73,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 140,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 861,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7569,
            "range": "± 91",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 773,
            "range": "± 9",
            "unit": "ns/iter"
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
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9cd5c14887e14ff2d981c4bd6a6a81c161de2a14",
          "message": "chore(deps): bump criterion from 0.5.1 to 0.8.2 (#4)\n\nBumps [criterion](https://github.com/criterion-rs/criterion.rs) from 0.5.1 to 0.8.2.\n- [Release notes](https://github.com/criterion-rs/criterion.rs/releases)\n- [Changelog](https://github.com/criterion-rs/criterion.rs/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/criterion-rs/criterion.rs/compare/0.5.1...criterion-v0.8.2)\n\n---\nupdated-dependencies:\n- dependency-name: criterion\n  dependency-version: 0.8.2\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-03-21T01:13:02+09:00",
          "tree_id": "ca08474a1318af581054d9e5625b7fee4bde4fa8",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/9cd5c14887e14ff2d981c4bd6a6a81c161de2a14"
        },
        "date": 1774023647811,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9609,
            "range": "± 931",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 91864,
            "range": "± 2770",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1124098,
            "range": "± 44601",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 224449,
            "range": "± 2060",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 127015,
            "range": "± 2099",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 97563,
            "range": "± 955",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 26494,
            "range": "± 200",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/typo",
            "value": 41810,
            "range": "± 238",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 194272,
            "range": "± 6529",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 23154,
            "range": "± 302",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/identical",
            "value": 313,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/transposition",
            "value": 164,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/substitution",
            "value": 316,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/long_strings",
            "value": 2393,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/different_len",
            "value": 233,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 93,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 102,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 93,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 92,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 100,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 93,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 32,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 57,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 78,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 75,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 142,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 854,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7525,
            "range": "± 343",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 735,
            "range": "± 7",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5a693e7a5c2d3fdfaf3c3d7b852a84914e15a542",
          "message": "ci(actions): run tests on Ubuntu and macOS (#6)\n\n- add an OS matrix for the test job with fail-fast disabled\n- use OS-specific rust-cache keys for matrix runs",
          "timestamp": "2026-03-21T13:55:12+09:00",
          "tree_id": "0f5ce2cb98fda3fdfef8ef71115cdf8fec670485",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/5a693e7a5c2d3fdfaf3c3d7b852a84914e15a542"
        },
        "date": 1774069370983,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9610,
            "range": "± 64",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 93141,
            "range": "± 983",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1114110,
            "range": "± 66726",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 224444,
            "range": "± 3262",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 107026,
            "range": "± 4281",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 97098,
            "range": "± 3217",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 26438,
            "range": "± 253",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/typo",
            "value": 42442,
            "range": "± 1585",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 193047,
            "range": "± 2176",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 23066,
            "range": "± 1082",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/identical",
            "value": 313,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/transposition",
            "value": 163,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/substitution",
            "value": 319,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/long_strings",
            "value": 2402,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/different_len",
            "value": 225,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 93,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 97,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 93,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 92,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 101,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 93,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 32,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 57,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 78,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 74,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 138,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 852,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7518,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 736,
            "range": "± 7",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "oyoshot@gmail.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "oyoshot@gmail.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "distinct": true,
          "id": "a5f3a87068e39ceea26241235309ad23c97defc5",
          "message": "docs(agents): refresh repository guidelines for daemon and CLI flows",
          "timestamp": "2026-03-21T18:54:00+09:00",
          "tree_id": "c2bc1649118c842d7a3c8b211967f15b5e5cbfdb",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/a5f3a87068e39ceea26241235309ad23c97defc5"
        },
        "date": 1774087344852,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 8012,
            "range": "± 789",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 73221,
            "range": "± 703",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 943052,
            "range": "± 40698",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 194592,
            "range": "± 17585",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 106226,
            "range": "± 1255",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 77248,
            "range": "± 749",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 16019,
            "range": "± 447",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/typo",
            "value": 27307,
            "range": "± 158",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 160243,
            "range": "± 7182",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11320,
            "range": "± 168",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/identical",
            "value": 278,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/transposition",
            "value": 140,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/substitution",
            "value": 280,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/long_strings",
            "value": 2159,
            "range": "± 62",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/different_len",
            "value": 199,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 33,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 101,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 98,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 91,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 69,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 859,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7570,
            "range": "± 46",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 761,
            "range": "± 13",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bf39c8178e7876bd2b07164c0119e13781a3cb5e",
          "message": "feat(shell): chain subcommand popup after completion confirmation (#9)\n\n* feat(shell): chain subcommand popup after completion confirmation\n\nWhen a candidate is confirmed (Enter) or a single candidate is auto-inserted,\nautomatically trigger the next subcommand popup if the result ends with a\nspace or slash. This chains completions so that selecting \"go\" immediately\nshows go's subcommands.\n\nFor lazy-loaded completions (uv, mise, op, etc.), retry compsys once when\nthe first call returns 0 candidates — the first call triggers the deferred\nload and the second retrieves results. This retry also fires at subcommand\nposition (empty naive_prefix) during normal typing, not just chains.\n\nAlso fix single-candidate auto-insert to add trailing space for\ncommand/alias/builtin/function/file kinds, matching Rust text_with_suffix().\nGuard gather fallback to require non-empty naive_prefix, preventing file\nglob on empty prefix.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): chain after compsys command completion\n\n* fix(shell): restore chained gather fallback\n\n* fix(shell): preserve chained redraw after popup confirm\n\n* fix(shell): preserve chained redraw for single match\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-21T23:45:11+09:00",
          "tree_id": "4a8286f6d3d197216ec23969437c8c0ef31ab6de",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/bf39c8178e7876bd2b07164c0119e13781a3cb5e"
        },
        "date": 1774104800982,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 8018,
            "range": "± 817",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74026,
            "range": "± 479",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 938131,
            "range": "± 48012",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 195238,
            "range": "± 9082",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 98536,
            "range": "± 5347",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 77060,
            "range": "± 845",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 15907,
            "range": "± 360",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/typo",
            "value": 28102,
            "range": "± 597",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 163714,
            "range": "± 4242",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11361,
            "range": "± 245",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/identical",
            "value": 279,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/transposition",
            "value": 141,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/substitution",
            "value": 280,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/long_strings",
            "value": 2163,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "damerau_levenshtein/different_len",
            "value": 207,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 101,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 98,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 92,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 70,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 856,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7570,
            "range": "± 88",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 749,
            "range": "± 14",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a1d87aa1ce647a99a6955798cf8c3bbaf630504e",
          "message": "perf(fuzzy): incremental filtering and cached query results (#10)\n\n* feat(fuzzy): always run Damerau-Levenshtein alongside nucleo matching\n\nThe DL fallback previously only fired when nucleo returned zero results.\nIn practice, nucleo almost always matched something via subsequence,\nso typos like `calude` → `claude` were never corrected.\n\nNow DL runs unconditionally (for queries >= 2 chars) and its novel\nresults are appended after nucleo matches with HashSet deduplication.\nSmart case (case-insensitive when query is all lowercase) is applied\nto DL via eq_ignore_ascii_case, avoiding per-candidate to_lowercase()\nheap allocations by reusing char buffers.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* perf(fuzzy): reuse scratch buffers\n\n* perf(app): incrementally narrow fuzzy results\n\n* perf(app): cache query results for backspace\n\n* fix(fuzzy): rerank typo fallback matches\n\n* fix(fuzzy): resolve clippy derivable_impls and needless_range_loop warnings\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(fuzzy): skip typo fallback for exact matches\n\n* fix(fuzzy): skip dl fallback after smart exact hits\n\n* fix(fuzzy): make dl smart-case unicode-aware\n\n* refactor(fuzzy): make typo matching fallback-only\n\n* test(bench): add unicode fuzzy benchmarks\n\n* fix: resolve clippy warnings\n\n* fix(app): preserve filtering after public state changes\n\n* Revert \"fix(app): preserve filtering after public state changes\"\n\nThis reverts commit 21906eff00b11104a03c7a0256c09a552d27069b.\n\n* refactor(fuzzy): delegate filter() to filter_matches()\n\nEliminate ~70 lines of duplicated logic. filter() now delegates to\nfilter_matches() and maps ScoredMatch → ScoredCandidate, removing\nthe separate damerau_levenshtein_fallback_candidates(),\nsort_empty_query_results(), and sort_scored_results() functions.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* docs(app): note unbounded cached_filters growth\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(fuzzy): remove typo correction fallback\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-22T14:38:48+09:00",
          "tree_id": "24301ba7772ab3aa6793671c7e40e14571af6b9b",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/a1d87aa1ce647a99a6955798cf8c3bbaf630504e"
        },
        "date": 1774158491043,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7445,
            "range": "± 653",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 69195,
            "range": "± 475",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 907225,
            "range": "± 48058",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 191570,
            "range": "± 5866",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100788,
            "range": "± 2991",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75017,
            "range": "± 838",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20063,
            "range": "± 1763",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 18844,
            "range": "± 97",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12055,
            "range": "± 52",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 310877,
            "range": "± 2425",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 305434,
            "range": "± 1831",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 266642,
            "range": "± 1701",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 294638,
            "range": "± 3205",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26671,
            "range": "± 470",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 305525,
            "range": "± 6927",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3335948,
            "range": "± 28520",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 150883,
            "range": "± 2941",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 111862,
            "range": "± 832",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 361365,
            "range": "± 3465",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 729,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 71,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 856,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7576,
            "range": "± 62",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 747,
            "range": "± 4",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "72bd222a68dfc78a31d2cd0bc8284a5d07691fbc",
          "message": "fix: stabilize popup handoff reuse (#17)\n\n* fix(shell): smooth tab popup handoff\n\n* fix(shell): align cached fallback prefix length\n\n* fix(daemon): gate popup frame reuse\n\n* fix(shell): invalidate popup snapshot on full buffer changes\n\n* fix(shell): refresh cursor before popup reuse\n\n* fix(shell): clear popup state before subprocess fallback\n\n* fix(shell): degrade cleanly on reuse protocol mismatch\n\n* fix(shell): recompute candidates before popup reuse\n\n* fix(shell): validate geometry before popup reuse\n\n* fix(shell): restore flicker-free popup handoff\n\n* fix(daemon): make popup handoff deterministic\n\n* fix(daemon): redraw prompt before popup reuse\n\n* fix(shell): require handoff token for popup reuse\n\n* docs(handoff): explain why reuse token avoids zero\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* docs(daemon): explain three-way initial frame decision\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(daemon): remove legacy_visible reuse path\n\nThe shell plugin already sends reuse_token=N exclusively and never\nsends reuse=1, so the legacy_visible fallback was dead code.\n\nAlso renames tracing field reuse_visible to reuse_requested for clarity.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): invalidate popup snapshot on terminal resize\n\nTRAPWINCH already clears the popup, but there is a race where Tab\nmay be pressed before the signal is delivered.  Guard against this\nby recording COLUMNS/LINES in the snapshot and checking them before\nreuse.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-22T20:37:54+09:00",
          "tree_id": "2f2c633801f153612d739f1fe42e9f924954894f",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/72bd222a68dfc78a31d2cd0bc8284a5d07691fbc"
        },
        "date": 1774180026730,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7242,
            "range": "± 809",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 73826,
            "range": "± 519",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 902845,
            "range": "± 14816",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 190299,
            "range": "± 1314",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100605,
            "range": "± 927",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 74772,
            "range": "± 2548",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 19949,
            "range": "± 202",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 18823,
            "range": "± 1001",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12037,
            "range": "± 107",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 311097,
            "range": "± 1546",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 305127,
            "range": "± 5113",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 266920,
            "range": "± 1071",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 296384,
            "range": "± 8482",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26662,
            "range": "± 350",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 304952,
            "range": "± 3761",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3341550,
            "range": "± 48593",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 150360,
            "range": "± 4661",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 111514,
            "range": "± 2165",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 354857,
            "range": "± 4647",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 740,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 70,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 858,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7573,
            "range": "± 60",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 747,
            "range": "± 7",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bfc137c9bac6004c190c03a389034f0f7bdd2622",
          "message": "fix(shell): prefer zsh/net/socket over deprecated zsh/net/unix (#20)\n\nzsh/net/unix is no longer shipped on some distros (e.g. Arch Linux)\nthat only provide zsh/net/socket. Both modules expose the same\nzsocket builtin for Unix domain sockets, but zsh/net/socket is the\ndocumented replacement in zsh 5.9+.\n\nTry zsh/net/socket first, falling back to zsh/net/unix for older\nenvironments. This fixes daemon startup on Arch and similar distros.\n\nCloses #19\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-23T14:16:36+09:00",
          "tree_id": "5bb59605cc90e7e6e1b02eacde151886b9896071",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/bfc137c9bac6004c190c03a389034f0f7bdd2622"
        },
        "date": 1774243547739,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 6738,
            "range": "± 140",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74143,
            "range": "± 394",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 860851,
            "range": "± 33933",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 202974,
            "range": "± 827",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 103849,
            "range": "± 4770",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 74997,
            "range": "± 533",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 18706,
            "range": "± 249",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 17153,
            "range": "± 279",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 10713,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 308220,
            "range": "± 7556",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 301167,
            "range": "± 7656",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 263037,
            "range": "± 6234",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 292157,
            "range": "± 6632",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 25598,
            "range": "± 145",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 290430,
            "range": "± 1921",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3193843,
            "range": "± 18869",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 140761,
            "range": "± 661",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 105973,
            "range": "± 1078",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 348551,
            "range": "± 1694",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 589,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 36,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 105,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 93,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 92,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 57,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 121,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 817,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7409,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 737,
            "range": "± 15",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6e2c2d87ed95ccc3e009410488dda02385d59d97",
          "message": "fix(ui): skip popup render when filtered candidates are empty (#13) (#21)\n\nGuard all four render/complete entry points so that an empty\nfiltered_indices after App::new bails out before drawing.  This\nprevents the border-only popup that appeared when the shell reused\ncached candidates whose fuzzy filter produced no matches.\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-23T14:46:44+09:00",
          "tree_id": "70399e7bf0dfd356100687a3f0035060aebd5616",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/6e2c2d87ed95ccc3e009410488dda02385d59d97"
        },
        "date": 1774245365555,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7334,
            "range": "± 198",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74542,
            "range": "± 983",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 905108,
            "range": "± 56235",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 191730,
            "range": "± 1591",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100815,
            "range": "± 1060",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75110,
            "range": "± 988",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20200,
            "range": "± 242",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 18887,
            "range": "± 340",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12479,
            "range": "± 949",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 315170,
            "range": "± 2517",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 309248,
            "range": "± 14025",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 270738,
            "range": "± 2017",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 299734,
            "range": "± 12092",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26797,
            "range": "± 488",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 304446,
            "range": "± 3112",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3343766,
            "range": "± 22044",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 150521,
            "range": "± 6867",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 112050,
            "range": "± 978",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 359292,
            "range": "± 5862",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 736,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 95,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 38,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 51,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 70,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 853,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7589,
            "range": "± 140",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 739,
            "range": "± 7",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a70cf099f56c67c18df647411be010b41e12576b",
          "message": "fix(ui): defer popup highlight until user navigates (#22)\n\n* fix(ui): defer popup highlight until user navigates (#14)\n\nChange App.selected from usize to Option<usize> so the popup opens\nwith no candidate highlighted.  None means the user has not navigated\nyet; the first Down arrow activates Some(0) and Up activates the last\nitem.  Confirm with no selection now returns the filter text instead\nof an empty string, matching Cancel semantics.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(ui): return filter_text on confirm with no selection\n\nWhen the user presses Enter without navigating, the direct-execution\npath now returns the current filter text (exit code 1) instead of\nempty output, matching the daemon Confirm-None and Cancel semantics.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(app): encapsulate selected field behind accessor methods\n\nMake the selected field private and expose selected() getter and\nset_selected() (test-only) setter.  All test code now uses these\nmethods instead of direct field access.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-23T15:29:04+09:00",
          "tree_id": "69b6f57d23d8d62831d3f6ce1d85b23f4cd42df2",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/a70cf099f56c67c18df647411be010b41e12576b"
        },
        "date": 1774247905263,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7353,
            "range": "± 52",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75516,
            "range": "± 943",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 917052,
            "range": "± 62152",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 192308,
            "range": "± 5391",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101392,
            "range": "± 2124",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76770,
            "range": "± 761",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20220,
            "range": "± 152",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19071,
            "range": "± 244",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11846,
            "range": "± 702",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 310239,
            "range": "± 1512",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 303309,
            "range": "± 2707",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 265135,
            "range": "± 1808",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 299217,
            "range": "± 7915",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26512,
            "range": "± 483",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 302508,
            "range": "± 1730",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3319937,
            "range": "± 16022",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 154565,
            "range": "± 1336",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 115162,
            "range": "± 6842",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 369951,
            "range": "± 38472",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 732,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 33,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 70,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 856,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7588,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 746,
            "range": "± 8",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "36491eb42245eab74563dafb091ee23b7b929f0c",
          "message": "fix(ui): auto-select first candidate in interactive complete mode (#24)\n\n* fix(ui): auto-select first candidate in interactive complete mode (#23)\n\nAfter #22 changed `selected` to `None` by default, entering interactive\ncomplete mode via Tab no longer highlighted the first candidate until\na second keypress. Additionally, filtering (type_char / backspace)\nreset the selection back to None, losing the highlight.\n\nFix by calling `app.move_down()` at three points in the complete path:\n  - before the initial frame (both run_complete and handle_complete)\n  - after type_char filtering\n  - after backspace filtering\n\nThe daemon's initial-frame reuse optimisation (NONE / prompt-patch) and\nthe associated `CompleteReuse` type are removed because the highlight\nstate always differs from the prior render frame. The render path\nremains unchanged so #14's deferred highlight is preserved.\n\nCloses #23\nCloses #25\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(ui): reselect first complete candidate after filtering\n\n* fix(ui): confirm top complete candidate after filtering\n\n* fix(ui): keep complete selection visible after filtering\n\n* fix(ui): preserve typed text after complete filtering\n\n* fix(ui): preserve common-prefix confirm in complete mode\n\n* fix(daemon): preserve reused popup highlighting\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-23T19:05:21+09:00",
          "tree_id": "97dd6a72d266c259ca593abf889583fd260336ae",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/36491eb42245eab74563dafb091ee23b7b929f0c"
        },
        "date": 1774260915439,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7424,
            "range": "± 73",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75369,
            "range": "± 1001",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 916364,
            "range": "± 75830",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 190112,
            "range": "± 2818",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101361,
            "range": "± 959",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76005,
            "range": "± 7677",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20128,
            "range": "± 1172",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19076,
            "range": "± 509",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11797,
            "range": "± 782",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 310634,
            "range": "± 9657",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 303614,
            "range": "± 5250",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 265793,
            "range": "± 19911",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 293254,
            "range": "± 2049",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26583,
            "range": "± 287",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 304412,
            "range": "± 1356",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3324131,
            "range": "± 231325",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 154469,
            "range": "± 1847",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 114215,
            "range": "± 548",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 364848,
            "range": "± 4448",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 743,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 71,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 855,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7583,
            "range": "± 91",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 747,
            "range": "± 5",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b72138d67468f662aeaab4468253a3cf884f5413",
          "message": "fix(shell): prevent fast typing from dropping characters (#28)\n\n* fix(shell): prevent fast typing from dropping characters\n\nRemove the `read -t 0` tty buffer flush in `_zacrs_get_cursor_pos`\nthat consumed pending user keystrokes before the DSR cursor query.\n\nAdd two `PENDING` guards in `_zacrs_line_pre_redraw` so that heavy\nwork (compsys, gather, render) is skipped while the user is still\ntyping. The next `line-pre-redraw` fires after ZLE processes the\nqueued keystrokes and retries with `PENDING == 0`.\n\nCloses #27\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): query cursor position before compsys in Tab path\n\nMove the DSR cursor query to the start of _zacrs_tab_complete,\nbefore the heavy compsys/gather phase.  Right after ZLE processes\nthe Tab key the tty input buffer is empty, so the query always\ngets a clean response.  Keys typed while compsys runs stay in the\nbuffer and are later consumed naturally by the daemon interactive\nloop (raw-mode /dev/tty read), preserving type-ahead.\n\nThis eliminates the need for the tty buffer flush in\n_zacrs_get_cursor_pos: every call site now guarantees an empty\nbuffer (auto-trigger via PENDING guards, Tab via early query).\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): address review — revert early DSR, fix PENDING retry\n\nRevert the early DSR query added in the previous commit: moving\n_zacrs_get_cursor_pos to the top of _zacrs_tab_complete forced every\nnon-reuse Tab press to pay the DSR cost (up to 1 s timeout on\nterminals that don't respond), even for no-candidate or single-\ncandidate paths that never open a popup.  The drain in\nget_cursor_pos is restored so the Tab path keeps a clean DSR\nresponse (matching pre-fix behaviour).\n\nFix the PENDING guard state management so skipped buffers are\nalways retried on the next redraw:\n\n  - Guard #1 (before compsys): move _zacrs_prev_lbuffer update to\n    AFTER the PENDING check.  A PENDING-skip now leaves prev_lbuffer\n    at its old value, so the next line-pre-redraw still sees a\n    changed LBUFFER and re-enters the processing path.\n\n  - Guard #2 (before render): reset _zacrs_prev_lbuffer to \"\" before\n    returning.  This forces the next redraw to retry even if the\n    queued input didn't change LBUFFER (e.g. arrow keys, Home/End).\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): replace DSR flush with robust byte-by-byte parser\n\nReplace the `read -t 0` tty flush and `read -d R` DSR reader with\na byte-by-byte loop that matches the full `\\e[row;colR` pattern.\n\nThe old approach had two problems:\n  - The flush explicitly discarded buffered keystrokes\n  - `read -d R` stopped at the first 'R' in the buffer, which\n    could be a user keystroke rather than the DSR terminator\n\nThe new parser reads one byte at a time and applies a regex match\nafter each byte.  It correctly handles stale keystrokes in the tty\nbuffer even when they contain 'R' or '['.  Any bytes preceding the\nESC are consumed as a side-effect of reading through the shared tty\nbuffer — this is inherent to the single-buffer tty design and the\nauto-trigger path avoids it entirely via PENDING guards.\n\nA 256-byte safety limit prevents unbounded reads if no DSR response\narrives.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): recover Tab type-ahead via daemon KEY injection\n\n_zacrs_get_cursor_pos now saves any pre-DSR keystrokes (bytes that\npreceded the \\e[row;colR response) in the global _zacrs_cursor_stale\ninstead of silently discarding them.\n\n_zacrs_invoke_daemon re-injects the saved keystrokes into the daemon\ninteractive loop as individual KEY commands, right after raw-mode\nentry and before the normal key-read loop.  The daemon processes\nthem as filter input, so typing \"st\" during compsys immediately\nfilters the popup to matching candidates.  If the daemon sends DONE\nduring injection (e.g. all candidates filtered away), the main loop\nis skipped via an _inject_done flag.\n\nThe subprocess fallback (_zacrs_invoke) and the auto-trigger path\n(_zacrs_render) clear _zacrs_cursor_stale without injection, since\nthey have no interactive loop (subprocess) or are guarded by PENDING\nchecks (auto-trigger) respectively.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): recover ESC-prefixed type-ahead and subprocess fallback\n\nImprove type-ahead recovery in two areas flagged by review:\n\n1. ESC-prefixed keystrokes (arrows, Home, End, Alt-...):\n   Use MBEGIN from the DSR regex match to capture ALL bytes before\n   the DSR response, not just those before the first ESC.  The\n   injection loop now groups ESC-prefixed sequences (scanning until\n   a terminating letter or ~) into single KEY commands, matching\n   the main interactive loop's behaviour.\n\n2. Subprocess fallback (_zacrs_invoke):\n   Push stale bytes back to ZLE via `zle -U` so they are processed\n   after the widget returns, instead of silently discarding them.\n   The daemon path remains the preferred recovery mechanism (direct\n   KEY injection into the interactive loop).\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): recover stale bytes on all invoke_daemon early-return paths\n\nThe initial_done branch (daemon sends DONE before the interactive\nloop) and the error branches (NONE without reuse, unknown response)\nall returned without handling _zacrs_cursor_stale.  Push the saved\nkeystrokes back to ZLE via `zle -U` and clear the global on every\nearly-return path that follows _zacrs_get_cursor_pos, ensuring no\ntype-ahead is silently lost and no stale data leaks to the next\ninvocation.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): recover stale bytes on zsocket connect failure\n\nWhen zsocket fails after _zacrs_get_cursor_pos has already consumed\ntype-ahead into _zacrs_cursor_stale, push the bytes back to ZLE\nand clear the global before returning.  The caller falls back to\n_zacrs_invoke with pre-computed cursor coordinates, so its own\nzle -U branch is never reached — this was the last uncovered\nearly-return path.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(shell): extract response handler from daemon interactive loops\n\nDeduplicate FRAME/DONE/NONE response handling in the injection and\nmain loops of _zacrs_invoke_daemon into a shared helper function\n_zacrs_complete_handle_response.  Also replace per-call `local -a`\narray allocation in the DONE branch with inline parameter expansion.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-24T00:59:19+09:00",
          "tree_id": "3c48aa39be867999da7cd508aa1e5d210f85190f",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/b72138d67468f662aeaab4468253a3cf884f5413"
        },
        "date": 1774282115542,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7376,
            "range": "± 836",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75653,
            "range": "± 504",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 918047,
            "range": "± 39198",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 193143,
            "range": "± 2096",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101896,
            "range": "± 603",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76512,
            "range": "± 575",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20238,
            "range": "± 422",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19208,
            "range": "± 159",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11836,
            "range": "± 103",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 313679,
            "range": "± 4588",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 306529,
            "range": "± 3642",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 269327,
            "range": "± 2769",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 296185,
            "range": "± 3192",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 27260,
            "range": "± 807",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 303823,
            "range": "± 2816",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3325619,
            "range": "± 22955",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 154641,
            "range": "± 1938",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 114881,
            "range": "± 2038",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 369382,
            "range": "± 7202",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 731,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 115,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 91,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 70,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 857,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7601,
            "range": "± 886",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 750,
            "range": "± 11",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "874eb2dfc60a36041ed444bf312f43a7379af098",
          "message": "fix(core): panic on multi-byte UTF-8 filenames in compute_common_prefix (#31)\n\n* fix(core): panic on multi-byte UTF-8 filenames in compute_common_prefix\n\nSnap byte-level common-prefix length back to a valid char boundary\nbefore slicing, preventing panics on CJK, emoji, and accented\nfilenames.\n\nCloses #30\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* style: apply rustfmt to multibyte test cases\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-25T10:11:54+09:00",
          "tree_id": "fa5732cb2ba67302f01304bbe308634a1ac044c9",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/874eb2dfc60a36041ed444bf312f43a7379af098"
        },
        "date": 1774401663471,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7507,
            "range": "± 550",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 71122,
            "range": "± 833",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 915331,
            "range": "± 61491",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 192933,
            "range": "± 1517",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 103534,
            "range": "± 1319",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76311,
            "range": "± 2124",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20215,
            "range": "± 1338",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19119,
            "range": "± 716",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11802,
            "range": "± 129",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 310388,
            "range": "± 1576",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 303845,
            "range": "± 4426",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 265691,
            "range": "± 2158",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 292859,
            "range": "± 13705",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 27328,
            "range": "± 907",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 306689,
            "range": "± 6869",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3348928,
            "range": "± 119085",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 154143,
            "range": "± 1447",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 114489,
            "range": "± 1657",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 367601,
            "range": "± 4089",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 751,
            "range": "± 56",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 91,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 70,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 852,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7495,
            "range": "± 76",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 754,
            "range": "± 6",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0d778df5d63cfd9a765695b709f0c4a092433a3c",
          "message": "fix(shell): prevent reuse of gather-derived popup on Tab (#33)\n\n* fix(shell): prevent reuse of gather-derived popup on Tab (#16)\n\nWhen auto-trigger built a popup from _zacrs_gather (heuristic fallback),\npressing Tab reused those candidates without running compsys, which could\ninsert incorrect text missing compsys-side formatting (quoting, suffix\nhandling, compadd -P/-S/-p transformations).\n\nTrack candidate provenance via from_gather flag through the snapshot and\ncache layers. Gather-derived popups are no longer reused on Tab —\ncompsys runs fresh, ensuring correct completion semantics. Compsys-derived\npopups continue to be reused flicker-free.\n\nAlso extract _zacrs_reset_cache helper to consolidate the three-site\ncache invalidation pattern.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): clear stale popup rows on daemon Tab redraw\n\nWhen the gather-popup reuse guard forces a fresh daemon FRAME,\nthe previous (taller) popup's bottom rows could remain on screen.\n\nClear only the old rows that the new frame won't overwrite, right\nbefore sysread draws the new popup.  This keeps the gap invisible\nand avoids the flicker that a full _zacrs_clear_popup before the\ndaemon call would introduce.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-25T13:33:29+09:00",
          "tree_id": "cabe95ed10427d4a1c8813b40de358e615c0f70e",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/0d778df5d63cfd9a765695b709f0c4a092433a3c"
        },
        "date": 1774413767450,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7435,
            "range": "± 677",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75281,
            "range": "± 618",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 923445,
            "range": "± 37933",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 192615,
            "range": "± 2311",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101181,
            "range": "± 2065",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76388,
            "range": "± 6815",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20164,
            "range": "± 263",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19090,
            "range": "± 216",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11809,
            "range": "± 72",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 310328,
            "range": "± 3403",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 304084,
            "range": "± 11008",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 266391,
            "range": "± 1270",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 299657,
            "range": "± 8852",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26538,
            "range": "± 189",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 303463,
            "range": "± 26711",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3317277,
            "range": "± 35438",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 154322,
            "range": "± 1660",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 114580,
            "range": "± 751",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 364118,
            "range": "± 9688",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 743,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 95,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 71,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 847,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7479,
            "range": "± 35",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 744,
            "range": "± 56",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "oyoshot@gmail.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "oyoshot@gmail.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "distinct": true,
          "id": "afa74d942dfecf7e693a04334b5be77abfac7901",
          "message": "chore: remove initial design docs in favor of issue tracking\n\nDesign notes and architecture analysis in docs/ were written as\ninitial Coding Agent context. Now that decisions and problems are\ntracked via GitHub Issues, these files are redundant.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-25T14:25:14+09:00",
          "tree_id": "3e975c498a8478c5529bc63169eb83896c1a0f57",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/afa74d942dfecf7e693a04334b5be77abfac7901"
        },
        "date": 1774416783986,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7576,
            "range": "± 81",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 76652,
            "range": "± 270",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 921501,
            "range": "± 11594",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 193108,
            "range": "± 2073",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101399,
            "range": "± 1436",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 77011,
            "range": "± 270",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20096,
            "range": "± 72",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19053,
            "range": "± 68",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11795,
            "range": "± 47",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 309617,
            "range": "± 1028",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 302555,
            "range": "± 1198",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 265175,
            "range": "± 5485",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 292301,
            "range": "± 1821",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26479,
            "range": "± 68",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 302835,
            "range": "± 1495",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3313052,
            "range": "± 10119",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 156957,
            "range": "± 2970",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 114229,
            "range": "± 1082",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 369024,
            "range": "± 2481",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 743,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 91,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 70,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 845,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7488,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 743,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "aa09fd828815eea72fd5bbbdf34322710c5eaf5e",
          "message": "fix(ui): auto-select first candidate regardless of common prefix length (#29) (#35)\n\nRemove the `filter_text == prefix` guard before `select_first()` in both\nthe subprocess and daemon complete paths. When the longest common prefix\nexceeds the typed prefix (e.g. typing \"car\" with candidates \"cargo\",\n\"cargo-add\"), the guard prevented auto-selection, requiring a second Tab.\n\nThe render path (auto-trigger) is unaffected as it never calls\n`select_first()`.\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-25T15:02:10+09:00",
          "tree_id": "1735d969f01ba2e1202782ad585b8f1baf415360",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/aa09fd828815eea72fd5bbbdf34322710c5eaf5e"
        },
        "date": 1774418987265,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7361,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75283,
            "range": "± 931",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 913077,
            "range": "± 13786",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 192977,
            "range": "± 955",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100601,
            "range": "± 330",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76084,
            "range": "± 228",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20132,
            "range": "± 306",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19079,
            "range": "± 277",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11794,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 309361,
            "range": "± 779",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 302937,
            "range": "± 2150",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 265385,
            "range": "± 1009",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 292734,
            "range": "± 1830",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26486,
            "range": "± 73",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 302902,
            "range": "± 1012",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3310895,
            "range": "± 54280",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 154015,
            "range": "± 2192",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 114532,
            "range": "± 874",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 368021,
            "range": "± 2712",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 738,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 70,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 134,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 846,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7478,
            "range": "± 77",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 743,
            "range": "± 16",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fe67f40345b95f3977140b614a0455ecd8163c22",
          "message": "feat(shell): add Tab-cycle completion mode (#18) (#36)\n\n* feat(shell): add Tab-cycle completion mode (#18)\n\nReplace blocking interactive loop with lightweight cycle-mode keymap.\nTab cycles through candidates with highlight-only updates (no LBUFFER\nmodification until accept/exit), cursor hiding during atomic\nclear+render to eliminate flicker, and cached cursor position to\navoid repeated DSR queries.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor: deduplicate shell helpers and extract Popup::format_metadata\n\nExtract shared logic from cycle and interactive completion paths:\n- _zacrs_parse_render_header: unifies 3 header parsing loops\n- _zacrs_collect_candidates: unifies candidate collection (compsys/gather/cache)\n- _zacrs_apply_single_candidate: unifies single-candidate immediate completion\n- Popup::format_metadata: consolidates metadata formatting from daemon.rs and main.rs\n\nAlso: use _zacrs_cycle_exit() in accept_line/send_break, remove dead\n_zacrs_cycle_pending_render variable, clear cycle state on exit.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): handle unbound keys during Tab-cycle mode\n\n- Bind Backspace (^? / ^H) to cancel in the cycle keymap so it\n  doesn't silently modify LBUFFER via the inherited main binding\n- Add a safety net in line-pre-redraw: if an unhandled key (e.g.\n  multi-byte character input) mutates LBUFFER during cycle mode,\n  auto-exit cycle and fall through to the normal auto-trigger flow\n- Skip the \"OK\" daemon header prefix in _zacrs_parse_render_header\n  so it never transiently sets _zacrs_parsed_tty_len to a non-numeric\n- Use saturating_sub in App::move_up() to guard against a theoretical\n  panic if max_visible were ever 0\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): eliminate Tab-cycle popup flicker with selective clear\n\nReplace blanket clear of all previous popup rows with selective clear\nthat only erases rows not covered by the new popup. Also switch from\nhead -c (fork+exec) to sysread builtin and drop redundant cursor::Show.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): eliminate auto-trigger popup flicker and cursor jump\n\nDefer popup clear in line-pre-redraw so _zacrs_render can batch\nold-popup clear + new-popup draw in a single output group with cursor\nhidden. This prevents the visible blank frame between clear and draw.\n\n- _zacrs_clear_popup: add cursor hide/show, group writes via { } > /dev/tty\n- _zacrs_render daemon path: save old popup geometry, clear all old rows\n  atomically before drawing new popup; replace head -c with sysread\n- _zacrs_line_pre_redraw: defer clear to render, add explicit clear at\n  early-return points where no new popup will be drawn\n- Error/EMPTY/socket-fail paths: clear stale popup properly\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): add sysread error handling to cycle render path\n\nMirror the tty_ok guard from _zacrs_render into\n_zacrs_cycle_render_and_apply so a daemon crash mid-response correctly\nclears the popup and marks the daemon unavailable instead of leaving\n_zacrs_popup_visible=1 with nothing drawn.\n\nAlso add a sync comment noting the two daemon paths must stay aligned.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): exit cycle mode immediately on EMPTY daemon response\n\nWhen the daemon returns EMPTY during Tab-cycle (no candidates match the\nfilter), exit cycle mode right away instead of falling through to the\nsubprocess fallback which would produce the same EMPTY result.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(shell): simplify redundant parameter expansion in apply_single_candidate\n\nRemove unnecessary outer ${} wrapping around the ##-expansion for\nextracting the candidate kind field.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): use _zacrs_cycle_exit in cycle render fallback path\n\nThe subprocess fallback in _zacrs_cycle_render_and_apply was manually\nresetting only _zacrs_cycle_active and the keymap, missing state cleanup\n(prev_lbuffer, candidates, prefix, original_lbuffer). Replace with\n_zacrs_cycle_exit which handles all cleanup consistently.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* test(ui): add unit test for Popup::format_metadata\n\nVerify the exact key=value format that the shell parser\n_zacrs_parse_render_header depends on, both with and without\nselected_original_idx.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): restore cursor visibility after render paths\n\nBoth _zacrs_render and _zacrs_cycle_render_and_apply hide the cursor\nwith \\e[?25l but never restore it with \\e[?25h. If sysread fails or\ntty_len is 0, the cursor stays invisible. Add cursor restore at the\nend of both atomic output blocks.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(shell,daemon): use tty_len key-value in render header\n\nReplace the fragile bare-number detection for tty_len in\n_zacrs_parse_render_header with an explicit tty_len=N key-value pair,\nconsistent with all other header fields. The daemon text protocol now\nemits \"OK ... tty_len=N\" instead of appending a bare number.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(protocol): remove old-client backward compat for flags byte\n\nAlways expect the flags byte in binary protocol Render requests.\nReturn a parse error instead of silently defaulting to None when the\nflags byte is missing.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(daemon): introduce RenderParams to reduce handle_render args\n\nReplace 6 individual parameters with a RenderParams struct, removing\nthe need for #[allow(clippy::too_many_arguments)].\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* docs(shell): clarify index mapping in cycle_apply_selected\n\nAdd a comment explaining that selected_original_idx maps into the\nRust-side all_candidates array, which corresponds 1:1 with the shell\ncands array.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): guard against empty sel_line in cycle_apply_selected\n\nIf selected_original_idx is out of range for the candidates array,\nsel_line becomes empty and LBUFFER would be truncated to just the\nbase prefix. Add an early return guard to preserve LBUFFER unchanged.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): move tty_ok declaration before output group\n\nMove `local tty_ok=1` outside the `{ } > /dev/tty` block in\n_zacrs_cycle_render_and_apply so the variable scope is visually\nclear.  zsh does not create a subshell for `{ }`, so behavior is\nunchanged, but declaring it before the block makes intent explicit.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(protocol): use safe u16 conversion for selected index\n\nReplace `selected.map(|s| s as u16)` with `and_then(try_from.ok())`\nto avoid silent truncation when selected index exceeds u16::MAX.\nOverflow now yields None (no selection), which is safe because\napp.set_selected already bounds-checks against filtered_indices.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(shell): rename cycle_render_and_apply to cycle_render_selected\n\nThe function only renders the popup with a highlighted selection —\nit does not modify LBUFFER.  Rename to _zacrs_cycle_render_selected\nand update the docstring to match the actual behavior.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* docs(shell): document multi-byte input behavior in cycle keymap\n\nExplain that unbound keys in the _zacrs_cycle keymap (copied from\nmain) fall through to self-insert, and the line-pre-redraw hook\ndetects the resulting LBUFFER mutation to auto-exit cycle mode.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(shell): extract _zacrs_daemon_send_render to reduce duplication\n\nMove the shared daemon connection logic (zsocket connect, send render\nrequest, read+parse response header) into a single helper function.\nBoth _zacrs_render and _zacrs_cycle_render_selected now call the\nhelper and only handle the tty draw phase and error paths themselves,\nwhich differ between auto-trigger (full clear) and cycle (selective\nclear) modes.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(shell): extract _zacrs_daemon_draw_atomic to reduce render duplication\n\nConsolidate the atomic clear+draw output groups from _zacrs_render and\n_zacrs_cycle_render_selected into a shared helper. The selective flag\ncontrols whether all previous rows are cleared (auto-trigger) or only\nrows outside the new popup region (cycle mode).\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(daemon): use safe usize::from instead of as usize for selected\n\nConsistent with the safe conversion approach established in 357176e.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-26T15:33:08+09:00",
          "tree_id": "00b42ec7e50d3345fe51f3d5b775c7a6a449db82",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/fe67f40345b95f3977140b614a0455ecd8163c22"
        },
        "date": 1774507247414,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7412,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75423,
            "range": "± 274",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 910188,
            "range": "± 10721",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 191411,
            "range": "± 2543",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100219,
            "range": "± 562",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76104,
            "range": "± 610",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20136,
            "range": "± 161",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19099,
            "range": "± 138",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11809,
            "range": "± 576",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 310063,
            "range": "± 1017",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 303359,
            "range": "± 1550",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 266041,
            "range": "± 1490",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 293364,
            "range": "± 1697",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26547,
            "range": "± 171",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 303324,
            "range": "± 1102",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3317922,
            "range": "± 9202",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 154530,
            "range": "± 791",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 114549,
            "range": "± 369",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 365172,
            "range": "± 2330",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 734,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 71,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 861,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7584,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 743,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3c53619ea08c12510b63b9c2e358a4897f15664d",
          "message": "fix(shell): enable chained completion popup after cycle-mode Space confirm (#37)\n\n_zacrs_cycle_accept_space had two bugs preventing chained completion:\n1. _zacrs_suppressed=1 caused line-pre-redraw to return early before\n   reaching the chain_retry logic\n2. _zacrs_cycle_exit set prev_lbuffer=\"$LBUFFER\", making line-pre-redraw\n   think nothing changed\n\nRemove suppressed flag and override prev_lbuffer=\"\" so the auto-trigger\nhook detects the buffer change and fires compsys for next-level candidates\n(e.g. subcommands after completing a command name).\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-26T15:58:41+09:00",
          "tree_id": "e1c99c3bc1b5c03f63a65586e591368977cf033d",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/3c53619ea08c12510b63b9c2e358a4897f15664d"
        },
        "date": 1774508769950,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7423,
            "range": "± 101",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75883,
            "range": "± 1505",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 899387,
            "range": "± 9734",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 193922,
            "range": "± 2488",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 102415,
            "range": "± 388",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76399,
            "range": "± 411",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20134,
            "range": "± 537",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19113,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11802,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 310363,
            "range": "± 1390",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 304125,
            "range": "± 1191",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 266267,
            "range": "± 1279",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 293400,
            "range": "± 1860",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26643,
            "range": "± 102",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 304084,
            "range": "± 2034",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3323858,
            "range": "± 8600",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 155343,
            "range": "± 1043",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 115463,
            "range": "± 2184",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 370263,
            "range": "± 6425",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 745,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 71,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 845,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7481,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 747,
            "range": "± 3",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4cf66356a51347351fe391ac5edd4bd0d76e9684",
          "message": "fix(shell): clear stale POSTDISPLAY on cycle mode exit (#38)\n\nWhen the Tab-cycle widget modified LBUFFER (e.g. \"car\" → \"cargo\"),\nPOSTDISPLAY set by other plugins remained stale, causing ghost text\nartifacts like \"cargo go install --path .\" instead of \"cargo install\n--path .\".  Unset POSTDISPLAY in _zacrs_cycle_exit so the old value\nis never carried over after the buffer changes.\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-26T16:50:12+09:00",
          "tree_id": "264d89f7c7690a178e696ce462d04b224a6fdaa2",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/4cf66356a51347351fe391ac5edd4bd0d76e9684"
        },
        "date": 1774511870872,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7387,
            "range": "± 119",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75535,
            "range": "± 291",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 919296,
            "range": "± 12613",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 192403,
            "range": "± 927",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101161,
            "range": "± 363",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76125,
            "range": "± 1441",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20141,
            "range": "± 130",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19089,
            "range": "± 459",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11795,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 320337,
            "range": "± 4748",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 323936,
            "range": "± 3580",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 275291,
            "range": "± 5172",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 302264,
            "range": "± 4695",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 28031,
            "range": "± 1182",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 320368,
            "range": "± 13118",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3502629,
            "range": "± 149257",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 153755,
            "range": "± 4865",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 114417,
            "range": "± 1907",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 368213,
            "range": "± 2411",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 753,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 91,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 71,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 846,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7462,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 743,
            "range": "± 3",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e99aff9bedda9b17837ba861ec2fe9e3320183a1",
          "message": "refactor(daemon): deduplicate and restructure DaemonServer (#39)\n\n* refactor(daemon): extract cap_viewport_and_scroll helper\n\nDeduplicate the viewport capping and scroll-up computation logic\nthat was duplicated between handle_render and handle_complete.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(daemon): extract text protocol parsing helpers\n\nIntroduce parse_terminal_dims and read_prefix_and_tsv to deduplicate\nthe header parsing and body reading shared by the render and complete\nbranches in handle_text_connection.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(daemon): promote send_frame closure to method\n\nMove the send_frame closure out of handle_complete into a proper\nDaemonServer method, eliminating the captured theme/bindings bindings\nand making it independently testable.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(daemon): introduce CompleteParams struct\n\nReplace the 10-parameter handle_complete signature with a\nCompleteParams struct, removing the #[allow(clippy::too_many_arguments)]\nannotation and making call sites self-documenting.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-26T17:23:28+09:00",
          "tree_id": "4e2eb0d793db2fbd383c369a55fe431fe1839d59",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/e99aff9bedda9b17837ba861ec2fe9e3320183a1"
        },
        "date": 1774513866589,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7692,
            "range": "± 226",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75401,
            "range": "± 270",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 915160,
            "range": "± 16841",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 191314,
            "range": "± 2456",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100924,
            "range": "± 468",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76181,
            "range": "± 380",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20146,
            "range": "± 57",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19072,
            "range": "± 274",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11791,
            "range": "± 55",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 309156,
            "range": "± 6392",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 302976,
            "range": "± 983",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 265565,
            "range": "± 1154",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 292911,
            "range": "± 1373",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26839,
            "range": "± 451",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 306193,
            "range": "± 3776",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3346177,
            "range": "± 26313",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 156041,
            "range": "± 1463",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 114178,
            "range": "± 375",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 375207,
            "range": "± 17623",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 732,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 86,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 91,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 140,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 851,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7479,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 743,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f3cd49bf2a539cc960854a62f38a9793d1449289",
          "message": "fix(shell): remove redundant clear calls that cause popup flicker (#40)\n\n* fix(shell): remove redundant _zacrs_clear_popup calls that cause flicker\n\nThe subprocess fallback in _zacrs_render was preceded by a clear in\nthe daemon-unavailable branch, causing a double erase before redraw.\nSimilarly, _zacrs_cycle_render_selected cleared the popup before\ncalling _zacrs_render which already clears internally. Remove both\nredundant calls so the popup is erased exactly once.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): buffer popup draw into single write() with sync output markers\n\nReplace the multi-printf `{ } > /dev/tty` pattern in _zacrs_daemon_draw_atomic\nand _zacrs_clear_popup with a single buffered printf. This reduces 5-10\nwrite() syscalls per render to exactly one, and embeds Synchronized Output\nmarkers (\\e[?2026h/l) inside the same write so compliant terminals render\nthe clear+draw atomically without nesting conflicts with ZSH's own sync\nregions.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* perf(shell): skip DSR cursor query when popup is already visible\n\nWhen the popup is on screen and the terminal has not resized, reuse the\ncursor position from the previous render instead of sending \\e[6n and\nreading the response byte-by-byte. This eliminates one /dev/tty write\nand the blocking read loop per keystroke, reducing render latency.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-26T23:24:01+09:00",
          "tree_id": "181a4dde94a23851a707948259470f71cb98ba63",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/f3cd49bf2a539cc960854a62f38a9793d1449289"
        },
        "date": 1774535505033,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7236,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 73822,
            "range": "± 676",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 901215,
            "range": "± 15359",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 193235,
            "range": "± 865",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100885,
            "range": "± 527",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 74686,
            "range": "± 342",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 19522,
            "range": "± 184",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 18342,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11535,
            "range": "± 1202",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 333514,
            "range": "± 7624",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 328649,
            "range": "± 6705",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 290634,
            "range": "± 6960",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 319623,
            "range": "± 6676",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 27041,
            "range": "± 94",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 309363,
            "range": "± 1449",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3384633,
            "range": "± 20718",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 150259,
            "range": "± 829",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 112672,
            "range": "± 964",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 360240,
            "range": "± 7745",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 734,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 101,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 98,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 94,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 72,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 856,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7607,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 754,
            "range": "± 9",
            "unit": "ns/iter"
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
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "96ba47d0f41fa4d7da1bb4158366067973656547",
          "message": "chore(deps): bump toml from 1.0.7+spec-1.1.0 to 1.1.0+spec-1.1.0 (#42)\n\nBumps [toml](https://github.com/toml-rs/toml) from 1.0.7+spec-1.1.0 to 1.1.0+spec-1.1.0.\n- [Commits](https://github.com/toml-rs/toml/compare/toml-v1.0.7...toml-v1.1.0)\n\n---\nupdated-dependencies:\n- dependency-name: toml\n  dependency-version: 1.1.0+spec-1.1.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-03-27T14:46:38+09:00",
          "tree_id": "9c6fe016a54747adf0e7d401f19460498e1537f8",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/96ba47d0f41fa4d7da1bb4158366067973656547"
        },
        "date": 1774590852606,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7372,
            "range": "± 214",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74199,
            "range": "± 346",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 894468,
            "range": "± 19659",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 194242,
            "range": "± 6243",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100645,
            "range": "± 654",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 74777,
            "range": "± 398",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20062,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 18836,
            "range": "± 165",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11983,
            "range": "± 54",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 307302,
            "range": "± 17780",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 301646,
            "range": "± 4249",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 263253,
            "range": "± 9868",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 291516,
            "range": "± 5173",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26323,
            "range": "± 59",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 301525,
            "range": "± 955",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3296152,
            "range": "± 26954",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 152181,
            "range": "± 849",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 112928,
            "range": "± 3440",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 360789,
            "range": "± 7481",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 720,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 69,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 867,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7609,
            "range": "± 134",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 756,
            "range": "± 3",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "efe0ee00937c51cccee43a830c0840b55116c1ed",
          "message": "chore: enable LTO and single codegen-unit for bench profile (#45)\n\nMatch the release profile settings so benchmarks measure\nperformance closer to the shipped binary.\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-30T15:17:05+09:00",
          "tree_id": "219c69a714ada4151aa0d814ff7203309ffb32d6",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/efe0ee00937c51cccee43a830c0840b55116c1ed"
        },
        "date": 1774851880435,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7256,
            "range": "± 210",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74114,
            "range": "± 188",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 895791,
            "range": "± 16990",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 190273,
            "range": "± 2345",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100699,
            "range": "± 272",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75077,
            "range": "± 425",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 19936,
            "range": "± 50",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 18832,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11983,
            "range": "± 97",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 306791,
            "range": "± 2659",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 300583,
            "range": "± 3906",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 262324,
            "range": "± 651",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 290615,
            "range": "± 1470",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26344,
            "range": "± 179",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 301267,
            "range": "± 3693",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3293694,
            "range": "± 34253",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 150914,
            "range": "± 2052",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 112891,
            "range": "± 548",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 360230,
            "range": "± 2694",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 730,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 48,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 69,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 857,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7592,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 756,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "41c9d587b54067a96e1b08b5a16bbb8248099ab4",
          "message": "refactor(input): move popup key handling from Zsh to Rust (#43)\n\n* feat(daemon): move cycle-mode key handling from Zsh to Rust (#41)\n\nAdd KeyAssembler for stateful ESC-sequence assembly in input.rs and a\npersistent cycle_start command in daemon.rs.  The Zsh plugin now sends\nraw key bytes over the Unix socket; the daemon interprets them and\nreplies with FRAME/DONE/NONE, replacing 6 widgets, 13 keybindings, and\n~250 lines of shell logic with a single catch-all _zacrs_cycle_handle\nwidget.\n\nKey changes:\n- input.rs: KeyAssembler + FeedResult, parse_single_byte extraction,\n  stack-based CSI reconstruction\n- daemon.rs: handle_cycle loop, setup_session/apply_navigation helpers\n- shell: daemon-driven cycle mode, deferred popup draw after keymap\n  switch to prevent ZSH redraw from erasing the initial frame\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(cycle): add Rust-owned subprocess fallback for cycle sessions\n\n* fix(input): make escape cancel cycle immediately via raw sequence forwarding\n\n* refactor(shell): simplify tab popup session\n\n* refactor(daemon): remove cycle session plumbing\n\n* fix(shell): retrigger popup after space completion\n\n* fix(shell): restore popup completion actions\n\n* fix(shell): clear popup before executing completion\n\n* fix(shell): refresh prompt before accepting line\n\n* fix(shell): restore popup session chaining and passthrough\n\n* fix(input): passthrough unhandled subprocess keys\n\n* fix(input): leave ctrl-j to zsh\n\n* fix(daemon): honor terminfo shift-tab sequences\n\n* fix(daemon): use is_multiple_of for clippy 1.94 lint\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(input): preserve terminal key sequences\n\n* fix(shell): pass terminfo shift-tab to complete fallback\n\n* fix(daemon): preserve utf-8 key input in popup sessions\n\n* fix(input): parse tty bytes with termwiz\n\n* test(daemon): cover control-key passthrough\n\n* test(input): document passthrough event policy\n\n* test(input): cover passthrough special keys\n\n* fix(test): satisfy clippy utf-8 length check\n\n* bench(daemon): isolate benchmark daemon\n\n* fix(bench): satisfy clippy for daemon helper\n\n* fix(input): relax split escape timeout\n\n* fix(daemon): drain oversized key payloads\n\n* fix(input): preserve long escape passthrough\n\n* fix(input): widen timing margin in long escape passthrough test\n\nReduce sender sleep from ESC_SEQUENCE_TIMEOUT/4 (12.5ms) to 2ms so\nthe data reliably arrives within the 50ms poll timeout on loaded\nmacOS CI runners.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(protocol): deduplicate decode_hex_bytes\n\nMove the shared hex-to-bytes decoder into protocol.rs so both main.rs\nand daemon.rs reference a single implementation.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): align escape sequence timeout with Rust side\n\nIncrease sysread timeout in _zacrs_read_key_input from 20ms to 50ms to\nmatch ESC_SEQUENCE_TIMEOUT in input.rs, reducing the risk of split\nescape sequences being misclassified on slower schedulers.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(daemon): move doc comment to correct function\n\nThe `cap_viewport_and_scroll` doc comment was incorrectly attached to\n`apply_navigation` after extraction.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(input): unify subprocess input path with daemon protocol\n\nThe subprocess `complete` command no longer opens /dev/tty directly.\nInstead, the shell spawns it as a coproc and communicates via\nstdin/stdout using the same KEY/FRAME/DONE text protocol as the daemon.\nThis eliminates ESC sequence timeout logic from Rust entirely — the\nshell handles key assembly — and removes the flaky CI tests that\ndepended on thread-sleep timing margins.\n\n- Add `--cols`/`--rows` to `complete` CLI (subprocess can't query\n  terminal size over pipes)\n- Add `daemon::run_stdio_complete()` public wrapper that reuses\n  `handle_complete<R: BufRead, W: Write>` over stdin/stdout\n- Rewrite `run_complete()` from ~130 lines to ~20 lines\n- Delete `TtyInputReader`, `read_key_bytes`, `poll_reader`,\n  `ESC_SEQUENCE_TIMEOUT`, `ReadOutcome`, `TtyGuard`, `AppResult`\n- Delete 4 timing-sensitive `read_key_bytes_*` tests\n- Extract `_zacrs_popup_session_loop` shared by daemon and coproc paths\n- Rewrite `_zacrs_invoke` from one-shot pipe to coproc protocol\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(main): remove redundant Config::load on complete path\n\nConfig was loaded unconditionally at the top of main() but only used\nby the Render subcommand. The Complete path loads its own config inside\nrun_stdio_complete, resulting in a double disk read + TOML parse.\nMove the load into the Render branch where it is actually needed.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* perf(shell): eliminate subprocess spawning per keystroke in popup loop (#44)\n\nReplace od|tr process spawning (2-4 per keystroke) with zsh builtins:\n- Byte counting: LC_ALL=C ${#var} instead of od -tx1 | tr\n- UTF-8 lead byte detection: printf -v (builtin) instead of od\n- UTF-8 accumulation: sysread call counter instead of re-encoding\n\nRemove _zacrs_input_nbytes and _zacrs_utf8_sequence_len (no longer needed).\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(daemon): remove read_tsv thin wrapper\n\nMake read_tsv_payload pub directly instead of wrapping it\nwith an identical single-line function.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* docs(input): clarify Action::None vs Option<Action> semantics\n\nparse_raw_bytes returns Action::None (ignored by render path).\nparse_tty_bytes_with_shift_tab returns Option, where None means\npassthrough to shell (DONE 3).\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* Revert [profile.bench] from 36e5209\n\nMoved to a standalone PR (#45).\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): don't corrupt buffer on passthrough key in popup session (#46)\n\nWhen an unrecognized key (e.g. right arrow) was pressed in the popup,\nthe daemon returned DONE 3 with filter_text.  Two problems in\n_zacrs_apply_result caused breakage:\n\n1. LBUFFER was overwritten with filter_text (which includes the\n   auto-computed common prefix), clashing with stale autosuggestion\n   state and producing duplicated text like \"cargogo install --path .\".\n\n2. `unset POSTDISPLAY` cleared the zsh-autosuggestions ghost text\n   before the re-injected key could accept it.\n\nFix: for code 3 (passthrough), leave both LBUFFER and POSTDISPLAY\nunchanged so the re-injected key operates on the original shell state\nand autosuggestion acceptance works correctly.\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-30T18:46:03+09:00",
          "tree_id": "bd1e6d7c67e28b9f02f83397c68863bedace5d5f",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/41c9d587b54067a96e1b08b5a16bbb8248099ab4"
        },
        "date": 1774864444081,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7323,
            "range": "± 109",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74723,
            "range": "± 1444",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 904422,
            "range": "± 6337",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 190453,
            "range": "± 6691",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100085,
            "range": "± 2570",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75521,
            "range": "± 816",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 19928,
            "range": "± 197",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 18836,
            "range": "± 60",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 11992,
            "range": "± 95",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 309940,
            "range": "± 3824",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 303385,
            "range": "± 6121",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 264892,
            "range": "± 5063",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 293849,
            "range": "± 3459",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26344,
            "range": "± 395",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 301187,
            "range": "± 1038",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3302139,
            "range": "± 17746",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 151692,
            "range": "± 740",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 113080,
            "range": "± 523",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 356832,
            "range": "± 14847",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 736,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 113,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 69,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 856,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7604,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 754,
            "range": "± 5",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "94aac727fde2dc0556e9667ccdf287b37505d0a1",
          "message": "bench(daemon): add config hot-reload benchmarks (#69)\n\n* bench(daemon): add config hot-reload benchmarks\n\nAdd two benchmarks for the per-connection config reload path:\n- config_reload_mtime_check: steady-state stat() cost when config unchanged\n- config_reload_full: Config::load() + theme() + key_bindings() when config changed\n\nBoth use a temp config file for deterministic measurement.\n\nCloses #59\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* style(bench): use raw string for TOML constant and fix SAFETY comment\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-31T01:18:01+09:00",
          "tree_id": "3f46af52ca18cb905326456a14503aab21dd28b8",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/94aac727fde2dc0556e9667ccdf287b37505d0a1"
        },
        "date": 1774887984073,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7307,
            "range": "± 68",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75060,
            "range": "± 294",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 907440,
            "range": "± 37749",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 189255,
            "range": "± 2444",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100991,
            "range": "± 486",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75646,
            "range": "± 523",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20256,
            "range": "± 268",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19064,
            "range": "± 107",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12181,
            "range": "± 51",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 386010,
            "range": "± 9287",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 380039,
            "range": "± 11474",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 340575,
            "range": "± 11449",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 367390,
            "range": "± 9605",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 35653,
            "range": "± 2114",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 406787,
            "range": "± 20662",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 4453509,
            "range": "± 253211",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 153261,
            "range": "± 1173",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 113939,
            "range": "± 992",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 361452,
            "range": "± 1787",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 730,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 857,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7584,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 757,
            "range": "± 23",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d3afe76d010bbf06a52df19cf87d8f980cc17521",
          "message": "bench(input): add key input parsing benchmarks (#72)\n\n* bench(input): add key input parsing benchmarks\n\nAdd Criterion benchmarks for parse_raw_bytes() and\nmap_key_event_to_action() to establish a baseline for per-keystroke\noverhead and catch regressions.\n\nCloses #57\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* style: fix rustfmt formatting\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-31T01:58:06+09:00",
          "tree_id": "52feb4299e5546d70102c9e8c629d97362e6f59b",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/d3afe76d010bbf06a52df19cf87d8f980cc17521"
        },
        "date": 1774890381777,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7306,
            "range": "± 416",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74758,
            "range": "± 214",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 891580,
            "range": "± 58102",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 188608,
            "range": "± 2103",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 99935,
            "range": "± 2688",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 74718,
            "range": "± 244",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20199,
            "range": "± 645",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19030,
            "range": "± 83",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12125,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 311301,
            "range": "± 24728",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 306374,
            "range": "± 1243",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 268959,
            "range": "± 1362",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 293558,
            "range": "± 1147",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26693,
            "range": "± 81",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 305822,
            "range": "± 2567",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3335450,
            "range": "± 16217",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 152218,
            "range": "± 940",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 113582,
            "range": "± 2746",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 360542,
            "range": "± 2627",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 725,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 859,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7617,
            "range": "± 231",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 756,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fe8241ce19b495d3c599bdc8791bbc61e9d17937",
          "message": "ci: add typos spell checker to CI workflow (#73)\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-31T02:08:20+09:00",
          "tree_id": "51547d4fc0f46ba515878053b53eebbfc9d2c4c0",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/fe8241ce19b495d3c599bdc8791bbc61e9d17937"
        },
        "date": 1774890974472,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7300,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75159,
            "range": "± 446",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 901059,
            "range": "± 57172",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 193217,
            "range": "± 646",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 102221,
            "range": "± 652",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76789,
            "range": "± 379",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 22069,
            "range": "± 857",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19345,
            "range": "± 140",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 14386,
            "range": "± 990",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 312355,
            "range": "± 5638",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 307293,
            "range": "± 1321",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 271419,
            "range": "± 1321",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 295874,
            "range": "± 1030",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26749,
            "range": "± 195",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 306422,
            "range": "± 1492",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3334939,
            "range": "± 20220",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 153737,
            "range": "± 975",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 114605,
            "range": "± 1084",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 364028,
            "range": "± 2490",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 759,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 68,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 66,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 137,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 853,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7603,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 755,
            "range": "± 7",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3e143bc2ad5a50388a4e1a63f8a95a9a63dafbb3",
          "message": "bench(protocol): add serialization/deserialization benchmarks (#74)\n\n* bench(protocol): add serialization/deserialization benchmarks\n\nCover Request and Response serialize/deserialize paths with Criterion\nbenchmarks to detect regressions and isolate protocol overhead from\nsocket cost. Extract candidates_to_tsv into shared bench helpers.\n\nCloses #56\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* bench(protocol): add Shutdown request to serialize/deserialize benchmarks\n\nCover the remaining Request variant for completeness alongside Ping.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* bench(protocol): unwrap and sink deserialize/roundtrip results\n\nEnsure deserialize benchmarks fail fast on protocol regressions\ninstead of silently measuring the cheap error path. Wrap parsed\nvalues with black_box() to prevent dead-code elimination.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* bench(protocol): sink serialize outputs with black_box\n\nWrap serialize() return values with black_box() to prevent the\noptimizer from eliminating the output, especially for trivial\nPing/Shutdown/Empty variants.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* bench(protocol): unwrap and sink remaining request deserialize results\n\nApply the same unwrap+black_box pattern to ClearRequest, PingRequest,\nand ShutdownRequest deserialize benchmarks that was missed in the\nearlier fix for RenderRequest.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-31T13:38:06+09:00",
          "tree_id": "c0e8f66250a8257828ad0d9c01a056863fb82b4e",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/3e143bc2ad5a50388a4e1a63f8a95a9a63dafbb3"
        },
        "date": 1774932363340,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7337,
            "range": "± 87",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74638,
            "range": "± 365",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 900741,
            "range": "± 6189",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 192440,
            "range": "± 2182",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101017,
            "range": "± 217",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76017,
            "range": "± 204",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20286,
            "range": "± 92",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19024,
            "range": "± 533",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12141,
            "range": "± 92",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 313388,
            "range": "± 29905",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 308038,
            "range": "± 728",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 271953,
            "range": "± 1496",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 295128,
            "range": "± 797",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 27222,
            "range": "± 347",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 308467,
            "range": "± 628",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3362640,
            "range": "± 10134",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 152818,
            "range": "± 2572",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 114394,
            "range": "± 724",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 363013,
            "range": "± 2318",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 746,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 857,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7600,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 755,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4d8de98101fd7deac98dbb970f08bd882fe8bab5",
          "message": "bench(ui): add rendering pipeline benchmarks (#75)\n\n* bench(ui): add rendering pipeline benchmarks\n\nAdd isolated Criterion benchmarks for the three hottest rendering\nfunctions: Popup::compute (geometry), render_popup_to_bytes (full\nrender), and layout_candidate (per-row layout).\n\nVariants cover candidate-count scaling (50/200/1K), CJK text,\nthemed colors, long-description truncation, and description on/off.\n\nCloses #55\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(bench): correct inner width value and comment in layout_candidate bench\n\nThe inner width is MAX_POPUP_WIDTH(60) - 2 borders = 58, not 56.\nPADDING is used in popup content width calculation, not subtracted\nfrom the render inner width.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* refactor(bench): use ..Theme::default() for themed rendering bench\n\nAvoids listing every Theme field explicitly, making the benchmark\nresilient to future field additions.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(bench): remove misleading candidate-count axis from rendering benchmarks\n\nvisible_candidate_indices() is capped at max_visible (10 on 80×24),\nso varying total candidate count (50/200/1K) does not change the\nmeasured rendering work. Replace with a single 200-candidate pool\nper variant, keeping the meaningful axis: description style and\ntext encoding.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* bench(ui): add themed_selected variant to exercise highlight path\n\nThe existing themed benchmark never selects a candidate, so the\nselected_fg/selected_bg branch in render.rs is never hit. Add a\nthemed_selected variant with select_first() to cover the\nhighlighted-row rendering path.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* style(bench): apply rustfmt to rendering benchmarks\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(bench): correct misleading comment about long description content\n\nThe long-description helper generates ASCII text, not wide unicode\ncharacters. Reword to accurately describe what the benchmark exercises.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-31T15:22:27+09:00",
          "tree_id": "c1622f823258392e6be1b64238a12699961f44eb",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/4d8de98101fd7deac98dbb970f08bd882fe8bab5"
        },
        "date": 1774938626457,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7316,
            "range": "± 56",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75102,
            "range": "± 703",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 905664,
            "range": "± 13316",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 191808,
            "range": "± 11898",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101585,
            "range": "± 7503",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75617,
            "range": "± 201",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20357,
            "range": "± 87",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19106,
            "range": "± 283",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12228,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 315842,
            "range": "± 1678",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 310215,
            "range": "± 1666",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 273561,
            "range": "± 1820",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 299668,
            "range": "± 2254",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26779,
            "range": "± 183",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 306918,
            "range": "± 904",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3342710,
            "range": "± 6354",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 154300,
            "range": "± 339",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 114345,
            "range": "± 311",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 361968,
            "range": "± 2334",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 731,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 91,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 65,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 141,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 864,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7578,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 755,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cceb90e3b58da46438ee325ac57821b53e69608c",
          "message": "ci: add MSRV check (#76)\n\n* ci: add MSRV check to CI workflow\n\nSet rust-version = \"1.85\" in Cargo.toml (minimum for edition 2024) and\nadd a CI job that reads this value to verify the build with the MSRV\ntoolchain via cargo check.\n\nCloses #64\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(protocol): replace is_multiple_of with modulo for MSRV compatibility\n\n`usize::is_multiple_of` is stable since Rust 1.87 but our MSRV is\n1.85. Use the equivalent `% 2 != 0` check instead.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* ci(msrv): exclude bench targets from MSRV check\n\ncriterion requires a newer Rust than our MSRV. Use\n`cargo check --lib --bins --tests` to skip bench targets.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* ci(msrv): regenerate lockfile for MSRV-compatible dep resolution\n\nThe committed Cargo.lock pins criterion@0.8.2 which requires Rust\n1.86. Cargo validates all resolved packages (including dev-deps)\nagainst MSRV before compilation, so even --lib --bins fails.\n\nRegenerate the lockfile with the MSRV toolchain so the MSRV-aware\nresolver selects compatible dependency versions, and drop --tests\nto avoid compiling dev-dependency code.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(config): replace let-chain with nested if for MSRV compatibility\n\nlet-chains in if expressions are not stable in Rust 1.85. Split the\ncombined condition into nested if blocks.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* ci(msrv): guard against missing rust-version in Cargo.toml\n\nFail early with a clear error annotation if the sed extraction\nyields an empty string, instead of letting dtolnay/rust-toolchain\nfail with a confusing message.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-03-31T15:51:40+09:00",
          "tree_id": "8e3a8b4dfbb9b040671b1ecb94dfe413a3240df5",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/cceb90e3b58da46438ee325ac57821b53e69608c"
        },
        "date": 1774940383344,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7301,
            "range": "± 157",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75046,
            "range": "± 278",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 915098,
            "range": "± 12043",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 191746,
            "range": "± 1998",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101846,
            "range": "± 2358",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76252,
            "range": "± 598",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20299,
            "range": "± 62",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19077,
            "range": "± 71",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12174,
            "range": "± 46",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 311499,
            "range": "± 660",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 306555,
            "range": "± 1891",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 269545,
            "range": "± 944",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 295044,
            "range": "± 11210",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 27184,
            "range": "± 156",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 311213,
            "range": "± 1513",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3396321,
            "range": "± 39457",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 152233,
            "range": "± 764",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 113763,
            "range": "± 435",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 363569,
            "range": "± 2367",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 744,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 63,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 858,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7612,
            "range": "± 172",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 757,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "00c6ca617e295e5766db22363eb355896db97cc9",
          "message": "fix(shell): add cache-first lookup and debounce to auto-trigger path (#77)\n\n* fix(shell): add cache-first lookup and debounce to auto-trigger path\n\nSkip compsys/gather when cached candidates exist for the same lbase,\neliminating per-keystroke completion-system overhead during rapid\nBackspace.  When no cache is available (new command context), throttle\nthe heavy path with a 50 ms EPOCHREALTIME-based debounce so compsys\nis not hammered faster than it can complete.\n\nCloses #26\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): clear stale popup on debounce, reset debounce on cache/resize\n\n- Clear visible popup when debounce skips the heavy path (lbase just\n  changed, so the old popup content is stale)\n- Reset debounce timer in _zacrs_reset_cache so accept-line / send-break\n  do not suppress the first keystroke of a new prompt\n- Invalidate candidate cache on terminal resize (TRAPWINCH) to prevent\n  rendering from stale layout assumptions\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): invalidate candidate cache when prefix shrinks past cache point\n\nTrack the prefix length at cache population time.  When the current\nnaive_prefix is shorter than what compsys used to build the cache, the\ncached set may be incomplete (compsys filters by PREFIX).  Fall through\nto the heavy path so compsys can return the broader candidate set.\n\nPrevents stale narrow results after fast-paste then Backspace, e.g.\npasting \"git log\" then Backspacing to \"git l\" would only show log-\nrelated candidates instead of all l-prefixed subcommands.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n* fix(shell): bypass cache when chain-retry is pending\n\nAfter a directory completion (e.g. \"src/\"), _zacrs_chain_retry is set\nso the next redraw runs compsys fresh to discover the directory's\nchildren.  The cache-first path was consuming and clearing this flag,\ncausing the popup to show stale parent-context candidates instead of\nthe new directory contents.\n\nSkip the cache-first path when chain_retry is active so compsys can\npopulate candidates for the new completion context.\n\nCo-Authored-By: Claude Opus 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-04-02T10:19:08+09:00",
          "tree_id": "1219bfc3362c567435b29c85441df60663e688b2",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/00c6ca617e295e5766db22363eb355896db97cc9"
        },
        "date": 1775093223259,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7281,
            "range": "± 152",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74444,
            "range": "± 3005",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 895531,
            "range": "± 72466",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 189093,
            "range": "± 1334",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100990,
            "range": "± 329",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75111,
            "range": "± 882",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20296,
            "range": "± 152",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19018,
            "range": "± 48",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12140,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 310875,
            "range": "± 916",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 306079,
            "range": "± 4142",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 268110,
            "range": "± 3896",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 294635,
            "range": "± 2103",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26758,
            "range": "± 438",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 305963,
            "range": "± 1091",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3334932,
            "range": "± 8117",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 152685,
            "range": "± 7385",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 113412,
            "range": "± 419",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 362376,
            "range": "± 9217",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 745,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 65,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 137,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 859,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7593,
            "range": "± 372",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 754,
            "range": "± 11",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0d5c0e603f02a942dd60df5fabd11f653c7e7fa2",
          "message": "feat(completion): auto-insert unambiguous prefix before popup display (#78)\n\n* feat(completion): auto-insert unambiguous prefix before popup display (#51)\n\n- Add `[completion] auto_insert_unambiguous` config option (default: true)\n- Propagate common prefix via FRAME header (`common_prefix=<text>`) on\n  initial popup frame in both daemon and subprocess paths\n- Add `common_prefix` field to render metadata (`format_metadata`)\n- Shell: parse `common_prefix` from FRAME header and update LBUFFER/CURSOR\n  before entering the key loop, so prefix extension is visible immediately\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* refactor(completion): simplify common prefix extraction and frame building\n\n- Extract App::unambiguous_prefix() to deduplicate identical\n  filter_text/prefix length check across daemon.rs (×2) and main.rs\n- Avoid double Config::load() in run_render fallback path by passing\n  auto_insert_unambiguous as a parameter from main()\n- Replace format+push_str chain in send_frame with direct write! calls\n  to writer, eliminating intermediate String allocation\n- Use length-based LBUFFER slicing in shell instead of %-suffix pattern\n  to avoid treating prefix characters as glob patterns\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* style: apply rustfmt\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* refactor(completion): merge duplicate impl App block; document CompletionRaw default\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(completion): skip common_prefix emission when value contains spaces\n\nSpace-delimited FRAME/OK headers cannot safely carry a value that\ncontains spaces.  Guard both send_frame and format_metadata so they\nomit common_prefix rather than truncating it or corrupting tty_len\nparsing in the shell.  Add a test asserting the field is absent for\nspace-containing prefixes.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(completion): reset filter_text to typed prefix when auto_insert_unambiguous disabled\n\nWhen auto_insert_unambiguous = false, App was still initializing\nfilter_text to the computed common prefix (lcp), causing Cancel and\npassthrough paths to return the extended value even with the feature\noff.  Reset filter_text to the original typed prefix in setup_session\nso all exit paths respect the setting.\n\nAdd test: cancel with auto_insert_unambiguous=false returns empty text\n(filter_text == prefix), not the extended common prefix.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(completion): apply filter_text reset to render paths when auto_insert_unambiguous disabled\n\nsetup_session already reset filter_text for the interactive complete\npath, but handle_render and run_render were left unchanged.  Without\nthe reset the popup filter line would display the extended lcp instead\nof the typed prefix, and the metadata common_prefix logic was\ninconsistent.\n\nApply the same filter_text = prefix; update_filter() normalization to\nboth render paths.  Add a test confirming that handle_render emits no\ncommon_prefix field when auto_insert_unambiguous = false.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(completion): extend common_prefix header guard to ASCII control characters\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(shell): update prefix_len after common_prefix LBUFFER insertion\n\nWhen _f_common_prefix is inserted into LBUFFER, _zacrs_apply_result\nwas still stripping only the original prefix_len characters, causing\nthe inserted prefix tail to be duplicated on confirm/dismiss.\n\nUpdate prefix_len in the caller scope via Zsh dynamic scoping so that\n_zacrs_apply_result computes the correct base for both the daemon and\ncoproc paths.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* test(completion): add regression tests for ASCII control char header guard\n\nVerify that common_prefix values containing \\t, \\r, \\n, \\x1b, or \\x7f\nare suppressed in both the popup metadata (ui/popup.rs) and the FRAME\nheader emitted by send_frame (daemon.rs).\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* refactor(app): extract reset_filter_to_prefix to eliminate duplication\n\nConsolidate the three identical `filter_text = prefix.clone(); update_filter()`\ncall sites (main.rs, daemon.rs ×2) into a single App method.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* refactor(ui): extract is_safe_prefix helper to deduplicate header guard\n\nBoth send_frame and format_metadata checked the same space/control-char\ncondition inline. Centralise it in popup::is_safe_prefix so the rule\nlives in one place.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* refactor(ui): unify format_metadata common_prefix to Option<&str>\n\n- Change format_metadata signature from &str to Option<&str>, matching\n  the Option pattern already used by send_frame.\n- Update handle_render to use .then(|| ...).flatten() instead of\n  unwrap_or(\"\") / String::new() branches.\n- Update config tests to use ..Config::default() so new fields don't\n  require manual updates.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* refactor(completion): remove common_prefix from render metadata\n\nThe render path (handle_render / run_render) is used for live popup\ndisplay updates, not for interactive Tab sessions.  Auto-insert via\ncommon_prefix is handled exclusively in the complete path's FRAME\nheaders (_zacrs_popup_session_loop).  Passing None to format_metadata\nin both render callers makes the boundary explicit and removes a field\nthat was emitted but never consumed.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(shell): use prefix_len instead of \\${#prefix} in LBUFFER splice\n\n\\${#prefix} is the logical character count of the unquoted/expanded\nprefix string.  prefix_len is the raw LBUFFER character count that\ncompsys uses (set by _zacrs_compsys context detection).  They diverge\nfor quoted or escaped input, which would cause the wrong slice of\nLBUFFER to be replaced.  Use prefix_len consistently in both the guard\ncomparison and the slice arithmetic.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* test(completion): add coverage for common_prefix in FRAME vs render paths\n\n- Replace handle_render_no_common_prefix_when_auto_insert_disabled with\n  handle_render_never_emits_common_prefix, which asserts common_prefix is\n  always absent from render metadata (for both config values) since auto-\n  insert travels exclusively via FRAME headers.\n- Add handle_complete_initial_frame_includes_common_prefix_when_enabled:\n  confirms the first FRAME header carries common_prefix=git- when\n  auto_insert_unambiguous=true and candidates share a longer prefix.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* test(app): add unit tests for unambiguous_prefix and reset_filter_to_prefix\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* test(config): add TOML parse coverage for auto_insert_unambiguous\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* test: strengthen reset_filter_to_prefix and malformed-toml fallback assertions\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-04-02T17:23:03+09:00",
          "tree_id": "0bdc10924c2b4c1e008d2cf253a75ed2dc6c1733",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/0d5c0e603f02a942dd60df5fabd11f653c7e7fa2"
        },
        "date": 1775118667152,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7309,
            "range": "± 267",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75195,
            "range": "± 366",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 910591,
            "range": "± 4712",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 192161,
            "range": "± 2142",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101887,
            "range": "± 660",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75927,
            "range": "± 480",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20519,
            "range": "± 61",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19106,
            "range": "± 177",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12197,
            "range": "± 72",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 311821,
            "range": "± 1732",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 306417,
            "range": "± 1503",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 269935,
            "range": "± 1068",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 295436,
            "range": "± 3036",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26994,
            "range": "± 221",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 309527,
            "range": "± 3027",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3483851,
            "range": "± 84866",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 153591,
            "range": "± 1229",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 114227,
            "range": "± 393",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 365407,
            "range": "± 2736",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 748,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 68,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 863,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7622,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 758,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4bcc4422925180c6521ba4875a0f3fff724078e9",
          "message": "fix(shell): reset candidate cache when LBUFFER is cleared (#80)\n\nWhen the user deleted all typed characters, _zacrs_cached_candidates was\nleft intact. The next keystroke satisfied the cache-hit condition\n(${#naive_prefix} >= _zacrs_cached_prefix_len) and stale candidates from\nthe previous command were reused instead of running compsys afresh.\n\nCall _zacrs_reset_cache alongside _zacrs_clear_popup when LBUFFER is\nempty so the following input always triggers a fresh candidate collection.\n\nFixes #79\n\nCo-authored-by: Claude Sonnet 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-04-02T18:17:55+09:00",
          "tree_id": "73e6a8b5435c624fecf69e6060bd391738a656d0",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/4bcc4422925180c6521ba4875a0f3fff724078e9"
        },
        "date": 1775121955965,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7282,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 69585,
            "range": "± 324",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 906142,
            "range": "± 31637",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 190688,
            "range": "± 898",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101352,
            "range": "± 619",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75702,
            "range": "± 191",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20211,
            "range": "± 66",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19025,
            "range": "± 66",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12131,
            "range": "± 35",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 310348,
            "range": "± 1068",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 306348,
            "range": "± 2502",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 272566,
            "range": "± 9489",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 294066,
            "range": "± 1400",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26741,
            "range": "± 118",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 306758,
            "range": "± 842",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3347854,
            "range": "± 19123",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 152149,
            "range": "± 592",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 113752,
            "range": "± 724",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 363780,
            "range": "± 2310",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 746,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 857,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7602,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 756,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "391e23ad77ba305b851b86e4d34f7c50a99730a6",
          "message": "fix(shell): use prefix string for cache-hit check to fix history nav stale candidates (#82)\n\n* fix(shell): use prefix string for cache-hit check to fix history nav stale candidates\n\nThe previous cache-hit condition only checked prefix length:\n\n  (( ${#naive_prefix} >= _zacrs_cached_prefix_len ))\n\nHistory navigation (↑/↓) changes LBUFFER atomically without passing\nthrough empty, so neither the lbase-change guard nor the empty-LBUFFER\nguard (#79) caught the case. Navigating from \"cargo\" to \"a\" satisfied\nthe length condition (1 >= 1) and reused stale cargo candidates.\n\nIntroduce _zacrs_cached_prefix to store the actual prefix string at\ncache-build time and change the condition to a prefix-extension check:\n\n  [[ \"$naive_prefix\" == \"${_zacrs_cached_prefix}\"* ]]\n\n\"a\" does not start with \"c\", so the cache is correctly invalidated and\ncompsys runs fresh for the new input.\n\nFixes #81\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* refactor(shell): remove dead _zacrs_cached_prefix_len and reset chain_retry in reset_cache\n\n_zacrs_cached_prefix_len became dead code after the cache-hit condition\nwas changed to a prefix-string extension check. Remove the variable\nfrom its declaration, reset, and update sites.\n\nAlso add _zacrs_chain_retry=0 to _zacrs_reset_cache so that stale\nretry state from a previous command context is cleared alongside the\ncandidate cache, as suggested in code review.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(shell): store naive_prefix in _zacrs_cached_prefix for consistent cache-hit check\n\nThe guard uses naive_prefix on the left-hand side:\n\n  [[ \"$naive_prefix\" == \"${_zacrs_cached_prefix}\"* ]]\n\nbut the stored value was $prefix, which compsys can set to a different\nstring (e.g. without the opening quote in quoted completion contexts).\nThis mismatch caused unnecessary cache misses on every keystroke inside\nquoted arguments.\n\nStore naive_prefix instead so both sides of the comparison use the same\nconcept, making quoted completion as cache-efficient as unquoted.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-04-02T19:19:57+09:00",
          "tree_id": "992ab2aba4b27508bbc6dad2d3fa13822067456f",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/391e23ad77ba305b851b86e4d34f7c50a99730a6"
        },
        "date": 1775125673850,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7331,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74584,
            "range": "± 1837",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 899203,
            "range": "± 12250",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 190259,
            "range": "± 1411",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100945,
            "range": "± 470",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75796,
            "range": "± 518",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20244,
            "range": "± 171",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19055,
            "range": "± 139",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12138,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 312300,
            "range": "± 5397",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 306437,
            "range": "± 6144",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 270072,
            "range": "± 1654",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 295488,
            "range": "± 1619",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 27064,
            "range": "± 757",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 308465,
            "range": "± 3112",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3384141,
            "range": "± 61329",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 152949,
            "range": "± 2751",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 114449,
            "range": "± 1192",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 363613,
            "range": "± 6314",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 742,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 69,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 875,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7614,
            "range": "± 75",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 755,
            "range": "± 44",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e26c06235babe92e818199749f7e90030110b15e",
          "message": "fix(completion): use IPREFIX+PREFIX length for prefix_len to fix quoted completion (#84)\n\n* fix(completion): use IPREFIX+PREFIX length for prefix_len to fix quoted completion\n\nWhen LBUFFER contains an open (unclosed) quote such as `\"s`, zsh's (z)\nword-splitting flag fails to parse the unmatched quote and may return an\nempty array.  The old code fell through to prefix_len=0, causing\n_zacrs_apply_result to treat the entire LBUFFER as the base and prepend\nit to the inserted candidate text — producing doubled output like `\"ssrc`\ninstead of the expected `\"src`.\n\nIPREFIX+PREFIX (stored in _zacrs_ctx_prefix) is exactly the LBUFFER\nsuffix that compsys is completing, so ${#_zacrs_ctx_prefix} gives the\nprecise number of characters to strip without any shell-syntax parsing.\n\nFixes #15\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* docs(completion): soften prefix_len comment to avoid overstating IPREFIX+PREFIX identity\n\nPer Codex review: the phrase \"always equals the raw LBUFFER suffix\" was too\nstrong.  When compset -q or similar transforms are involved, QIPREFIX carries\nthe quoted context separately and the claim no longer holds literally.\n\nReword to say _zacrs_ctx_prefix is what *this implementation* uses for both\ncandidate reconstruction and LBUFFER trimming, making its length the correct\nstrip count within the scope of the current design.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* test(completion): add quoted-prefix regression tests for daemon complete session\n\nPin the protocol contract for IPREFIX-style prefixes so a regression is\nvisible from the Rust side.  Covers the four patterns called out in the\nCodex review:\n\n  - double-quoted prefix: `\"s` + candidate `\"src/`  (issue #15 scenario)\n  - single-quoted prefix: `'s` + candidate `'src/`\n  - assignment prefix:    `FOO=ba` + candidate `FOO=bar`\n  - option-equals prefix: `--opt=va` + candidate `--opt=value`\n\nThe shell-side fix (prefix_len = ${#_zacrs_ctx_prefix}) is not directly\nexercisable in Rust unit tests, but these cases confirm that the daemon\nreturns the correct DONE response when quoted candidate text is received.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(ci): apply cargo fmt and suppress \\\"ba\\\" typo false positive\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* docs(completion): clarify QIPREFIX caveat in prefix_len comment\n\nReplace the over-assertive \"even in quoted contexts where compset -q or\nsimilar transforms may affect QIPREFIX separately\" with an explicit\ncaveat that QIPREFIX is not modelled and deeply-nested quoting paths are\nuntested.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-04-03T02:03:01+09:00",
          "tree_id": "22f2fd09870afaf224ad0b14d4e47eed75fa425e",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/e26c06235babe92e818199749f7e90030110b15e"
        },
        "date": 1775149859676,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 6728,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 73410,
            "range": "± 279",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 847823,
            "range": "± 10330",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 204026,
            "range": "± 711",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101401,
            "range": "± 928",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 73810,
            "range": "± 254",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 18297,
            "range": "± 66",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 16664,
            "range": "± 287",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 10398,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 311279,
            "range": "± 10572",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 303217,
            "range": "± 12068",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 268052,
            "range": "± 11982",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 293434,
            "range": "± 10838",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 25454,
            "range": "± 262",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 289204,
            "range": "± 3144",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3179737,
            "range": "± 33817",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 138169,
            "range": "± 1199",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 104640,
            "range": "± 1159",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 337338,
            "range": "± 1726",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 582,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 104,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 94,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 89,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 59,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 59,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 121,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 817,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7333,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 805,
            "range": "± 20",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "oyoshot@gmail.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "oyoshot@gmail.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "distinct": true,
          "id": "c292977c8a45744705d997483934728c40242d1d",
          "message": "docs(agents): document handoff module and benchmark coverage",
          "timestamp": "2026-04-03T02:40:28+09:00",
          "tree_id": "078ee3b288e37a36511836d0df63c1d3722ac00e",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/c292977c8a45744705d997483934728c40242d1d"
        },
        "date": 1775152108485,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7312,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74971,
            "range": "± 481",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 901292,
            "range": "± 19581",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 192359,
            "range": "± 1937",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101033,
            "range": "± 540",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75680,
            "range": "± 305",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20418,
            "range": "± 561",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19034,
            "range": "± 72",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12131,
            "range": "± 127",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 311153,
            "range": "± 2568",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 306392,
            "range": "± 612",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 268267,
            "range": "± 938",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 295574,
            "range": "± 1866",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26788,
            "range": "± 210",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 305853,
            "range": "± 879",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3341950,
            "range": "± 17153",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 152778,
            "range": "± 815",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 113670,
            "range": "± 519",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 361192,
            "range": "± 2864",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 739,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 68,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 854,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7623,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 755,
            "range": "± 6",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1d7f110d6722dcdae6077bec4b8d97b717f1fd75",
          "message": "feat(daemon): move candidate-set cache ownership from Zsh to Rust daemon (#83) (#87)\n\n* feat(daemon): move candidate-set cache ownership from Zsh to Rust daemon\n\nImplements issue #83: the daemon now owns the primary candidate cache,\nkeyed by `${PID}:${PWD_percent_encoded}:${lbase_percent_encoded}`.\n\n- Add `candidate_cache` (HashMap) + `candidate_cache_order` (Vec) to\n  `DaemonServer`; capped at 8 entries with insertion-order eviction.\n  Re-inserting an existing key moves it to the most-recent position.\n- `render`/`complete` handlers accept optional `context_key=` param.\n  Cache-only request (no TSV) returns `CACHE_MISS` on miss so Zsh\n  can collect candidates and retry with a full payload.\n- `read_prefix_and_candidates` replaces `read_prefix_and_tsv`,\n  returning `Option<String>` to distinguish cache-only from full\n  requests; includes a 1 MB payload guard.\n- Zsh `_zacrs_line_pre_redraw`: cache-first strategy — attempt a\n  daemon cache lookup before running compsys/gather; fall back to the\n  heavy path only on `CACHE_MISS`.  Removes four shell-side cache\n  variables (`_zacrs_cached_candidates`, `_zacrs_cached_lbase`,\n  `_zacrs_cached_prefix`, `_zacrs_cached_from_gather`) and the fuzzy\n  fallback that relied on them.\n- Add 6 integration tests covering hit, miss, isolation, eviction, and\n  cross-command cache sharing.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(daemon): address post-review issues from Codex pass\n\n- read_prefix_and_candidates: add size guard on the first TSV line\n  (previously only subsequent lines were bounded; an oversized first\n  line bypassed the 1 MB cap and was stored in full)\n- _zacrs_invoke_daemon: accept context_key arg ($8); conditionally omit\n  TSV for cache-only requests; handle CACHE_MISS response (return 2)\n- _zacrs_complete_popup: propagate context_key to _zacrs_invoke_daemon;\n  on CACHE_MISS re-run _zacrs_collect_candidates and retry the daemon\n  call with fresh TSV; remove stale _zacrs_popup_snapshot_candidates\n  guard that blocked cache-hit re-entry\n- Replace socket-level cache integration tests with focused unit tests\n  that cover read_prefix_and_candidates (cache-only, payload, oversize)\n  and the LRU re-insert eviction order invariant\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(shell): restrict daemon candidate cache to argument position (lbase non-empty)\n\nAt command name position (lbase=\"\"), all first-word completions shared\nthe same context_key \"PID:PWD:\", causing cross-command cache poisoning:\n- Typing \"l\" → ls/loginctl/latex-git-log cached under \"PID:PWD:\"\n- Typing \"git\" → cache HIT with \"l*\" commands; fuzzy \"git\" matched\n  loginctl (lo-g-i-n-c-t-l) and latex-git-log → wrong candidates\n\nAt command name position, candidates depend on the current prefix word\nso a single shared cache key cannot safely serve multiple first words.\n\nFix: set context_key=\"\" when lbase is empty; guard the cache-first block\nin _zacrs_line_pre_redraw and context_key in _zacrs_complete_popup with\n`[[ -n \"$lbase\" ]]`. Command-level completion always takes the heavy path\n(compsys + gather), which is fast (PATH lookup) and avoids the collision.\nArgument-level completion (lbase non-empty) continues to use the daemon\ncache for fast per-keystroke popup updates.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(daemon): LRU read-refresh, EOF guard on TSV payload, EMPTY fallthrough\n\nThree correctness fixes from second Codex review pass:\n\n- get_cached_tsv: change to &mut self; call touch_cached_key on every\n  read so cache hits refresh recency, not just writes. Previously a\n  frequently-read key could still be evicted ahead of a less-used one.\n  touch_cached_key extracted as a helper reused by store_cached_tsv.\n\n- read_prefix_and_candidates: treat EOF-without-END as a protocol error\n  (ERROR missing END) instead of silently returning a partial TSV.\n  A half-written candidate payload would be stored in cache and corrupt\n  subsequent completions until the entry was evicted.\n\n- _zacrs_line_pre_redraw: EMPTY daemon response in the cache-first block\n  now falls through to the heavy path (compsys + gather) instead of\n  clearing the popup and returning. A stale cache entry that reports\n  EMPTY (e.g. after a directory change invalidates file candidates) no\n  longer suppresses completions that compsys would otherwise provide.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(shell): restore single-candidate apply and fix context_key collision\n\nTwo regressions in the daemon candidate cache path:\n\n1. Single-candidate immediate completion was bypassed when the popup was\n   rendered from a daemon cache hit (_zacrs_popup_snapshot_candidates=\"\").\n   Tab press entered the interactive daemon session instead of calling\n   _zacrs_apply_single_candidate.  Fix: also call _zacrs_collect_candidates\n   when candidates_str is empty at Tab time (reuse_visible=1 but no local\n   candidates).  Also add single-candidate check in the CACHE_MISS retry\n   path for defence-in-depth.\n\n2. context_key encoded only spaces, leaving ':' in PWD or lbase able to\n   produce collisions (e.g. PWD=/tmp/a:b lbase='c ' and PWD=/tmp/a\n   lbase='b:c ' would share the same key).  Fix: encode '%' → %25 first,\n   then ':' → %3A, then ' ' → %20 in both _zacrs_complete_popup and\n   _zacrs_line_pre_redraw.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-04-03T04:43:12+09:00",
          "tree_id": "0f6c8cec131af6c3e4755fcc8587c39fbd80436c",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/1d7f110d6722dcdae6077bec4b8d97b717f1fd75"
        },
        "date": 1775159467027,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7304,
            "range": "± 198",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74825,
            "range": "± 4642",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 905738,
            "range": "± 30402",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 192898,
            "range": "± 1864",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101373,
            "range": "± 395",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75742,
            "range": "± 919",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20206,
            "range": "± 629",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19021,
            "range": "± 189",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12134,
            "range": "± 95",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 311876,
            "range": "± 887",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 306344,
            "range": "± 8762",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 269037,
            "range": "± 1109",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 295098,
            "range": "± 2268",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26841,
            "range": "± 511",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 306240,
            "range": "± 977",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3344903,
            "range": "± 18002",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 152545,
            "range": "± 4927",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 113996,
            "range": "± 2735",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 363536,
            "range": "± 11050",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 741,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 859,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7621,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 756,
            "range": "± 5",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4c410a8e10032baebc96a969db8007726d1366cc",
          "message": "fix(shell): align auto popup candidates with tab completion (#90)",
          "timestamp": "2026-04-03T14:54:25+09:00",
          "tree_id": "b654afb11775c9b045cc749bf4db6a50134bff32",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/4c410a8e10032baebc96a969db8007726d1366cc"
        },
        "date": 1775196143364,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7259,
            "range": "± 81",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74528,
            "range": "± 1799",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 900557,
            "range": "± 14005",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 192598,
            "range": "± 1317",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101043,
            "range": "± 359",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75022,
            "range": "± 308",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20020,
            "range": "± 105",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 18820,
            "range": "± 760",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12049,
            "range": "± 204",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 311625,
            "range": "± 11209",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 305482,
            "range": "± 1831",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 266581,
            "range": "± 4202",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 294133,
            "range": "± 3852",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26632,
            "range": "± 140",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 305060,
            "range": "± 1661",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3326651,
            "range": "± 30012",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 151871,
            "range": "± 963",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 113269,
            "range": "± 6081",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 363355,
            "range": "± 4950",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 748,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 101,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 97,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 91,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 72,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 65,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 861,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7609,
            "range": "± 47",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 743,
            "range": "± 4",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4d6fdf46546fa2fd497c9e4bd86f1cdd57eda017",
          "message": "fix(shell): retry final auto popup for arg prefixes (#93)",
          "timestamp": "2026-04-03T16:21:46+09:00",
          "tree_id": "fc7b6582fd3d41d8ee5870100dda57d89c957be1",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/4d6fdf46546fa2fd497c9e4bd86f1cdd57eda017"
        },
        "date": 1775201382697,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7295,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 69309,
            "range": "± 237",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 887189,
            "range": "± 7867",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 192784,
            "range": "± 693",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100994,
            "range": "± 257",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75530,
            "range": "± 192",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20020,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 18783,
            "range": "± 141",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12047,
            "range": "± 70",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 310609,
            "range": "± 4634",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 305474,
            "range": "± 1464",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 267950,
            "range": "± 10049",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 294651,
            "range": "± 1388",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26699,
            "range": "± 754",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 305297,
            "range": "± 1242",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3335162,
            "range": "± 12190",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 151982,
            "range": "± 4064",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 113089,
            "range": "± 266",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 362573,
            "range": "± 2445",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 740,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 101,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 97,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 91,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 67,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 855,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7618,
            "range": "± 145",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 745,
            "range": "± 5",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "41c7110508f0147b0f7de50c4df41352c80f032d",
          "message": "feat(daemon): make candidate cache prefix-aware for safe auto-popup reuse (#94)\n\n* feat(daemon): make candidate cache prefix-aware\n\n* fix(daemon): require exact prefix match for cache reuse",
          "timestamp": "2026-04-03T22:37:52+09:00",
          "tree_id": "1b0f399a41adea5a400a7f90dedf3aea70f6f201",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/41c7110508f0147b0f7de50c4df41352c80f032d"
        },
        "date": 1775223944909,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7259,
            "range": "± 65",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74380,
            "range": "± 284",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 902406,
            "range": "± 5255",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 188981,
            "range": "± 2242",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100519,
            "range": "± 2170",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 74860,
            "range": "± 255",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20054,
            "range": "± 369",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 18840,
            "range": "± 102",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12092,
            "range": "± 90",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 311534,
            "range": "± 967",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 305275,
            "range": "± 5025",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 267996,
            "range": "± 5821",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 294577,
            "range": "± 904",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26748,
            "range": "± 648",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 305491,
            "range": "± 22028",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3335688,
            "range": "± 21791",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 151344,
            "range": "± 1464",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 112450,
            "range": "± 339",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 358800,
            "range": "± 3512",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 741,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 101,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 98,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 92,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 67,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 854,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7609,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 753,
            "range": "± 6",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "25c35a7f941482b34c801ff6936bb760c39d6925",
          "message": "feat(daemon): finish moving popup-session glue from Zsh into Rust (#96)\n\n* refactor(shell): unify apply flow with Rust apply metadata\n\n* refactor(daemon): return passthrough key bytes from Rust\n\n* refactor(shell): share DONE response parsing\n\n* refactor(ui): move stale popup row clearing into Rust\n\n* refactor(daemon): move daemon popup session loop into Rust client\n\n* refactor(shell): move subprocess popup session loop into Rust\n\n* fix(complete): preserve chained space completion behavior\n\n* refactor(main): group complete command args\n\n* refactor(protocol): centralize text protocol schema\n\n* fix(client): clear previous popup on immediate done\n\n* fix(client): restore tty mode without flushing input\n\n* fix(client): preserve bracketed paste payloads\n\n* fix(protocol): encode apply restore text",
          "timestamp": "2026-04-04T18:12:11+09:00",
          "tree_id": "1feec01235455d8564f33fe3930582884ecd0b35",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/25c35a7f941482b34c801ff6936bb760c39d6925"
        },
        "date": 1775294411291,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7284,
            "range": "± 77",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74358,
            "range": "± 484",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 905409,
            "range": "± 10739",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 191400,
            "range": "± 2463",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 101252,
            "range": "± 308",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75649,
            "range": "± 477",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20322,
            "range": "± 150",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19028,
            "range": "± 183",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12138,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 312805,
            "range": "± 593",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 307560,
            "range": "± 1042",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 270912,
            "range": "± 1773",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 296196,
            "range": "± 3207",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26748,
            "range": "± 89",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 307127,
            "range": "± 983",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3341301,
            "range": "± 17907",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 152799,
            "range": "± 4266",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 113638,
            "range": "± 1121",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 359267,
            "range": "± 3233",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 735,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 113,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 857,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7601,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 745,
            "range": "± 7",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f5269f2294c8fb7603d042f639a38277ad02c957",
          "message": "feat(completion): configurable smart suffix per candidate kind (#97)\n\n* feat(completion): make suffix rules configurable\n\n* fix(completion): preserve spacing for empty-kind singles\n\n* fix(completion): honor empty directory suffix overrides\n\n* fix(completion): honor command suffix override for empty-kind singles\n\n* fix(completion): honor command suffix override in popup confirm\n\n* fix(completion): honor command suffix override on dismiss\n\n* fix(shell): preserve compsys candidate kinds at command position\n\n* fix(shell): prefer functions over builtins in kind inference\n\n* refactor(completion): reuse complete path for single candidate\n\n* fix(completion): avoid executing single-candidate tab\n\n* fix(shell): skip cursor probe for single candidate\n\n* fix(shell): redraw after accept-single apply\n\n* fix(shell): avoid command suffix on path-like candidates",
          "timestamp": "2026-04-05T02:37:36+09:00",
          "tree_id": "72be6a42c9a65c81b2502ba542f0de9f427cc00a",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/f5269f2294c8fb7603d042f639a38277ad02c957"
        },
        "date": 1775324733313,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7280,
            "range": "± 65",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74457,
            "range": "± 289",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 897445,
            "range": "± 16622",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 190392,
            "range": "± 1663",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100827,
            "range": "± 606",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75299,
            "range": "± 214",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20429,
            "range": "± 75",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19060,
            "range": "± 238",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12191,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 310638,
            "range": "± 1197",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 306068,
            "range": "± 810",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 269238,
            "range": "± 939",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 295124,
            "range": "± 1112",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26745,
            "range": "± 187",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 305845,
            "range": "± 1147",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3343762,
            "range": "± 8272",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 151125,
            "range": "± 986",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 112832,
            "range": "± 581",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 361330,
            "range": "± 2244",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 743,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 113,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 91,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 854,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7606,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 754,
            "range": "± 16",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "86f8c3224b60bd2fe7d6c4446224c2c6806102c8",
          "message": "fix(popup): keep popup state stable on resize (#98)\n\n* feat(shell): forward terminal resize to popup session\n\n* fix(client): make resize self-pipe portable on macos\n\n* fix(daemon): clear old popup when resize shifts columns\n\n* refactor(daemon): own auto-popup reuse state\n\n* test(daemon): cover popup cache regressions\n\n* fix(shell): restore daemon single accept\n\n* fix(shell): refresh cursor cache after resize redraw\n\n* fix(daemon): recompute cursor position on resize\n\n* fix(shell): tighten WINCH popup handling\n\n* fix(client): reduce send_resize argument count to satisfy clippy\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(daemon): remove unreachable popup_key branch in complete cache resolution\n\nAfter the `if context_key.is_none()` guard, `context_key` is guaranteed\nto be Some, so the `else if let Some(key) = context_key` arm always\nmatches. The subsequent `else if popup_key` and `else` arms were dead\ncode that could never execute.\n\nReplace the else-if chain with a plain `else` that unwraps context_key\ndirectly, making the exhaustiveness explicit.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(client): save and restore errno in handle_sigwinch\n\nSignal handlers that call write(2) may clobber errno. Code interrupted\nmid-syscall (e.g. read_line_retry checking ErrorKind::Interrupted) reads\nerrno after the signal returns, so a clobbered value could mis-classify a\nhard I/O error as a retryable EINTR.\n\nSave errno before the write and restore it afterwards.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(client): tighten SigwinchPipe setup and teardown order\n\nSetup: publish the write-end fd before calling sigaction so that the\nhandler always sees a valid fd from the moment it is first invokable.\n\nTeardown: restore the previous handler before clearing the fd so that\nany SIGWINCH arriving during Drop is dispatched to the original handler\nrather than hitting handle_sigwinch with fd=-1 and being silently lost.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(client): make errno_location cross-platform for macOS\n\n__errno_location() is Linux-specific; macOS uses __error(). Introduce a\nthin errno_location() wrapper with #[cfg] so handle_sigwinch compiles\nand saves/restores errno correctly on both platforms.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(shell): skip TRAPWINCH reuse-redraw when terminal width changes\n\nAfter a width change the prompt and input line reflow, so the cached\n_zacrs_popup_cursor_row and _zacrs_last_render_cursor_col no longer\npoint to where the cursor actually is. Passing these stale values to\nthe daemon would misplace the redrawn popup.\n\nGuard the reuse-based redraw with (( _zacrs_popup_snapshot_columns == COLUMNS )).\nWhen width changes we fall through to _zacrs_clear_popup + _zacrs_reset_cache\nand the next ZLE event re-renders with correct geometry.\nHeight-only resizes continue to use the fast reuse path as before.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* fix(client): emit compile_error for unsupported OS in errno_location\n\nerrno_location() only has implementations for Linux and macOS.\nOn other platforms (FreeBSD, etc.) the function body would be empty\nand fail to compile with a confusing error.\n\nAdd a top-level compile_error! under #[cfg(not(any(linux, macos)))]\nso the failure is immediate and explains which platforms are supported.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* refactor(client): narrow send_resize to reject non-Resize session requests\n\nThe previous signature accepted any TextSessionRequest, so passing a Key\nvariant would silently skip the cursor-state update and serialise an\nincomplete KEY frame, desyncing the daemon protocol.\n\nAccept a (cursor_row, cursor_col, term_cols, term_rows) tuple instead and\nconstruct TextSessionRequest::Resize internally, making it impossible to\ncall with the wrong variant.\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* style(client): rustfmt compile_error! in errno_location\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-04-05T17:17:24+09:00",
          "tree_id": "9b0d2b4d685e595bf64faecdb86d46b3043ca75b",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/86f8c3224b60bd2fe7d6c4446224c2c6806102c8"
        },
        "date": 1775377526790,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7455,
            "range": "± 269",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74678,
            "range": "± 351",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 895854,
            "range": "± 7084",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 192340,
            "range": "± 2124",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100930,
            "range": "± 947",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75228,
            "range": "± 488",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20333,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19032,
            "range": "± 131",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12142,
            "range": "± 62",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 312806,
            "range": "± 1925",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 307818,
            "range": "± 7933",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 271201,
            "range": "± 830",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 295092,
            "range": "± 3798",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26942,
            "range": "± 160",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 307627,
            "range": "± 2025",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3363749,
            "range": "± 19773",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 151429,
            "range": "± 1080",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 113262,
            "range": "± 346",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 361042,
            "range": "± 1991",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 735,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 113,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 96,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 138,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 857,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7623,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 755,
            "range": "± 6",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b0ea5d1dcdde5b02d2bbaf941f54f9c859fe52d1",
          "message": "fix(client): remove tty cursor query from read_session_event (#99)\n\ncrossterm::cursor::position() sends an escape sequence to the terminal\nand reads back the response, which polluted test output and caused\nread_session_event_returns_resize_when_resize_fd_is_ready to fail when\nrun in a real terminal (cursor row returned actual terminal row instead\nof the passed-in value).\n\nUse the caller-supplied current_cursor_row/col directly. Resize events\ndo not change cursor position, so the next key event will update state\nas before.\n\nCo-authored-by: Claude Sonnet 4.6 <noreply@anthropic.com>",
          "timestamp": "2026-04-05T17:50:41+09:00",
          "tree_id": "0c2f2fec737af2643327ba813115beb5f6d6e2e5",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/b0ea5d1dcdde5b02d2bbaf941f54f9c859fe52d1"
        },
        "date": 1775379514824,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7300,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74725,
            "range": "± 360",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 897790,
            "range": "± 8066",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 195825,
            "range": "± 1943",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 100657,
            "range": "± 339",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 75535,
            "range": "± 366",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20460,
            "range": "± 58",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19029,
            "range": "± 116",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12134,
            "range": "± 47",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 313285,
            "range": "± 1264",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 307163,
            "range": "± 1143",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 271053,
            "range": "± 1098",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 295060,
            "range": "± 1410",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26840,
            "range": "± 294",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 307705,
            "range": "± 900",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3353428,
            "range": "± 10502",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 151243,
            "range": "± 738",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 112798,
            "range": "± 1861",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 361181,
            "range": "± 2455",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 710,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 113,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 136,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 857,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7597,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 754,
            "range": "± 4",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4cb4a24ddffbee8c0fcde4e82610b182654aa97f",
          "message": "feat(completion): add scoped command typo rescue (#103)\n\n* feat(completion): add scoped command typo rescue\n\n* bench(fuzzy): add command typo rescue cases\n\n* chore: bump msrv for frizbee\n\n* chore: satisfy clippy after msrv bump",
          "timestamp": "2026-04-15T23:42:59+09:00",
          "tree_id": "d29e38e9d301be311579f088ba45cc22f8ad4a63",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/4cb4a24ddffbee8c0fcde4e82610b182654aa97f"
        },
        "date": 1776264701146,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7492,
            "range": "± 314",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 79088,
            "range": "± 2427",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 998004,
            "range": "± 35512",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 219850,
            "range": "± 4321",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 104776,
            "range": "± 471",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 80303,
            "range": "± 1652",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 21584,
            "range": "± 631",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 20423,
            "range": "± 89",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 13212,
            "range": "± 41",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 311583,
            "range": "± 1489",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 305819,
            "range": "± 8170",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 268296,
            "range": "± 4920",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 295089,
            "range": "± 1188",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 26651,
            "range": "± 126",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 305219,
            "range": "± 1457",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3369322,
            "range": "± 107275",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 163853,
            "range": "± 915",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 121604,
            "range": "± 510",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 699948,
            "range": "± 6589",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 265916,
            "range": "± 3189",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 165585,
            "range": "± 1748",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 407991,
            "range": "± 2675",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 704,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 101,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 98,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 91,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 67,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 66,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 137,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 858,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7608,
            "range": "± 108",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 756,
            "range": "± 44",
            "unit": "ns/iter"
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
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d745333b9bcbe8e5c1c6c76c035b8cf7a95548db",
          "message": "chore(deps): bump dependabot/fetch-metadata from 2 to 3 (#101)\n\nBumps [dependabot/fetch-metadata](https://github.com/dependabot/fetch-metadata) from 2 to 3.\n- [Release notes](https://github.com/dependabot/fetch-metadata/releases)\n- [Commits](https://github.com/dependabot/fetch-metadata/compare/v2...v3)\n\n---\nupdated-dependencies:\n- dependency-name: dependabot/fetch-metadata\n  dependency-version: '3'\n  dependency-type: direct:production\n  update-type: version-update:semver-major\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-04-15T23:58:48+09:00",
          "tree_id": "c781d96fcae251ff5f72737f177a85bbd3bac973",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/d745333b9bcbe8e5c1c6c76c035b8cf7a95548db"
        },
        "date": 1776265643575,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7628,
            "range": "± 75",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 79251,
            "range": "± 593",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 978793,
            "range": "± 12267",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 220240,
            "range": "± 3680",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 106199,
            "range": "± 344",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 80023,
            "range": "± 3512",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 21267,
            "range": "± 148",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 20214,
            "range": "± 407",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 12846,
            "range": "± 50",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 301107,
            "range": "± 521",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 292181,
            "range": "± 735",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 255847,
            "range": "± 3707",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 284109,
            "range": "± 593",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 25660,
            "range": "± 64",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 292277,
            "range": "± 1509",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 3226619,
            "range": "± 10725",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 160046,
            "range": "± 7092",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 119201,
            "range": "± 2146",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 684468,
            "range": "± 20695",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 269823,
            "range": "± 2333",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 167046,
            "range": "± 5032",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 383475,
            "range": "± 11473",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 738,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 111,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 101,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 51,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 68,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 143,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 963,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 8502,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 800,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cf8a2108d14df4db5c14a824691b1a5821f49410",
          "message": "refactor(fuzzy): use frizbee for normal matching (#104)\n\n* refactor(fuzzy): use frizbee for normal matching\n\n* fix(fuzzy): preserve smart matching semantics\n\n* perf(fuzzy): avoid allocating normalized ascii matches\n\n* fix(fuzzy): keep smart normalization asymmetric\n\n* fix(fuzzy): restore unicode smart matching\n\n* test(fuzzy): cover decomposed accented queries",
          "timestamp": "2026-04-17T00:28:23+09:00",
          "tree_id": "8c029f2a749820cf9c1f800c0dc6cb2537ee385a",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/cf8a2108d14df4db5c14a824691b1a5821f49410"
        },
        "date": 1776353841941,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9135,
            "range": "± 158",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 87235,
            "range": "± 746",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1014395,
            "range": "± 11284",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 217862,
            "range": "± 5994",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 124451,
            "range": "± 452",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 87132,
            "range": "± 442",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 27267,
            "range": "± 174",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 27529,
            "range": "± 150",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21256,
            "range": "± 1539",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 237714,
            "range": "± 1635",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 247535,
            "range": "± 1136",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 241056,
            "range": "± 1092",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 230739,
            "range": "± 1076",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23180,
            "range": "± 179",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 250758,
            "range": "± 2577",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2665051,
            "range": "± 25980",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 224354,
            "range": "± 1967",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 177216,
            "range": "± 637",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 823834,
            "range": "± 11648",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 281590,
            "range": "± 1361",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 359717,
            "range": "± 1732",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 490312,
            "range": "± 3902",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 732,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 50,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 148,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 99,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 52,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 71,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 143,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 957,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 8557,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 797,
            "range": "± 11",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d55f4bcf71936911b3fdf47f614fce47e3f4bd49",
          "message": "fix(ui): satisfy Rust 1.97 clippy (#118)",
          "timestamp": "2026-08-16T02:28:35+09:00",
          "tree_id": "db040e95191caa628a255d9fb95586524444b86b",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/d55f4bcf71936911b3fdf47f614fce47e3f4bd49"
        },
        "date": 1786815450288,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9254,
            "range": "± 217",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 85598,
            "range": "± 1775",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1006230,
            "range": "± 23330",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 214039,
            "range": "± 1460",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 123638,
            "range": "± 3977",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 86268,
            "range": "± 1683",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 27466,
            "range": "± 95",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 27294,
            "range": "± 100",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21175,
            "range": "± 1256",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 233424,
            "range": "± 1927",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 242520,
            "range": "± 1866",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 234634,
            "range": "± 1480",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 224504,
            "range": "± 4114",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 22283,
            "range": "± 154",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 242548,
            "range": "± 1790",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2577066,
            "range": "± 55687",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 224378,
            "range": "± 13330",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 177452,
            "range": "± 920",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 821054,
            "range": "± 9414",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 290583,
            "range": "± 1195",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 360939,
            "range": "± 2804",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 487926,
            "range": "± 2856",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 740,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 43,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 131,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 104,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 99,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 45,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 143,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 960,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 8522,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 798,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "31794b1ea7b9bd01f50738c7e2ec39b9bd2d7412",
          "message": "fix(shell): preserve directory completion suffixes (#119)\n\n* fix(shell): detect combined compadd file flags\n\n* test(shell): cover compadd file flag parsing",
          "timestamp": "2026-08-16T02:47:02+09:00",
          "tree_id": "72400cae86c9468f49a4c774d28c6ecdb530e589",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/31794b1ea7b9bd01f50738c7e2ec39b9bd2d7412"
        },
        "date": 1786816548869,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9068,
            "range": "± 369",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 85681,
            "range": "± 229",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1012061,
            "range": "± 49120",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 213596,
            "range": "± 932",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 123566,
            "range": "± 983",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 85689,
            "range": "± 337",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 27065,
            "range": "± 140",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 27299,
            "range": "± 139",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21512,
            "range": "± 50",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 229870,
            "range": "± 1295",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 241845,
            "range": "± 1371",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 235262,
            "range": "± 1497",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 224458,
            "range": "± 1761",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 22360,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 240055,
            "range": "± 1023",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2554119,
            "range": "± 10861",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 225338,
            "range": "± 1941",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 176714,
            "range": "± 1206",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 818035,
            "range": "± 3552",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 292636,
            "range": "± 2706",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 358448,
            "range": "± 1195",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 490014,
            "range": "± 4630",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 719,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 131,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 103,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 100,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 45,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 62,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 142,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 959,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 8510,
            "range": "± 71",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 797,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8d5b2177246b976c876dadeda529b5abd6bcd971",
          "message": "fix(shell): classify tilde-prefixed paths (#121)",
          "timestamp": "2026-08-17T02:54:18+09:00",
          "tree_id": "2156415e8db62bc1225e7885f678634bb9c18ee2",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/8d5b2177246b976c876dadeda529b5abd6bcd971"
        },
        "date": 1786903379374,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 8905,
            "range": "± 208",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 84519,
            "range": "± 2269",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1028192,
            "range": "± 38890",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 206795,
            "range": "± 2089",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 122649,
            "range": "± 467",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 84539,
            "range": "± 2279",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 26571,
            "range": "± 896",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 26775,
            "range": "± 835",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 20803,
            "range": "± 166",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 249732,
            "range": "± 1133",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 259853,
            "range": "± 4626",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 253698,
            "range": "± 2461",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 240153,
            "range": "± 10392",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 24201,
            "range": "± 105",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 260450,
            "range": "± 823",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2692476,
            "range": "± 116185",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 225457,
            "range": "± 2291",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 180036,
            "range": "± 714",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 814221,
            "range": "± 7376",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 292552,
            "range": "± 13290",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 346123,
            "range": "± 11004",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 492255,
            "range": "± 3236",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 745,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 95,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 92,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 45,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 62,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 845,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7482,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 743,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d9a15dcef0acc1970cb717ee9b6ec4a85cb81b88",
          "message": "feat(completion): add portable abbreviations (#122)\n\n* feat(completion): add portable abbreviations\n\n* feat(completion): prioritize user abbreviations\n\n* fix(completion): preserve abbreviation cursor on space\n\n* fix(protocol): encode multiline completion results\n\n* bench(completion): measure abbreviation scaling",
          "timestamp": "2026-08-17T03:27:03+09:00",
          "tree_id": "70f174a8eba73f8e030526f7aa11d5018e6f7943",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/d9a15dcef0acc1970cb717ee9b6ec4a85cb81b88"
        },
        "date": 1786905381337,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9383,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 89084,
            "range": "± 327",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1118098,
            "range": "± 46050",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 248200,
            "range": "± 1899",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 134270,
            "range": "± 640",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 90314,
            "range": "± 390",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 28454,
            "range": "± 439",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 27649,
            "range": "± 496",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21680,
            "range": "± 142",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 258292,
            "range": "± 2504",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 268768,
            "range": "± 2807",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 262986,
            "range": "± 9777",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 250375,
            "range": "± 1153",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 24655,
            "range": "± 114",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 265225,
            "range": "± 1416",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2779753,
            "range": "± 15509",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 247457,
            "range": "± 1600",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 194557,
            "range": "± 1035",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 873340,
            "range": "± 6549",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 291353,
            "range": "± 2449",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 330512,
            "range": "± 9358",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 91145,
            "range": "± 302723",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 162531,
            "range": "± 38238",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 756996,
            "range": "± 22928",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 569531,
            "range": "± 3747",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 688,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 110,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 99,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 91,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 62,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 866,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7709,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 842,
            "range": "± 4",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ad3d1dc5a1bd68ef3889190fe347d1e19c97020e",
          "message": "feat(shell): add zsh init command (#123)",
          "timestamp": "2026-08-17T03:49:47+09:00",
          "tree_id": "4139dd5000e520bc0c68ad0b58a30c9113496149",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/ad3d1dc5a1bd68ef3889190fe347d1e19c97020e"
        },
        "date": 1786906752183,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9325,
            "range": "± 46",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 88545,
            "range": "± 468",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1117759,
            "range": "± 38151",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 242455,
            "range": "± 1802",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 134229,
            "range": "± 297",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 89121,
            "range": "± 564",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 27334,
            "range": "± 202",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 27267,
            "range": "± 176",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21318,
            "range": "± 143",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 256112,
            "range": "± 1317",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 264709,
            "range": "± 17514",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 259146,
            "range": "± 1170",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 246170,
            "range": "± 1574",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 24871,
            "range": "± 168",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 265210,
            "range": "± 1277",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2767441,
            "range": "± 20901",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 249895,
            "range": "± 4382",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 193656,
            "range": "± 1018",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 870162,
            "range": "± 3707",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 293741,
            "range": "± 2064",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 337165,
            "range": "± 10216",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 92143,
            "range": "± 312582",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 164554,
            "range": "± 53069",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 765003,
            "range": "± 25038",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 571182,
            "range": "± 7927",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 750,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 110,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 98,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 91,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 869,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7719,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 843,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "865879b8376f9192c6a6916a82e98350e9a06712",
          "message": "fix(completion): keep inline abbreviations visible during typo rescue (#124)\n\n* fix(completion): render abbreviations without shell candidates\n\n* fix(completion): retain abbreviations during typo rescue\n\n* fix(protocol): distinguish empty render candidates\n\n* docs(protocol): clarify empty render payloads",
          "timestamp": "2026-08-17T04:50:14+09:00",
          "tree_id": "f2c593a65ce4ab2fa89a1427decbd2827566b4ca",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/865879b8376f9192c6a6916a82e98350e9a06712"
        },
        "date": 1786910375984,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9524,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 91395,
            "range": "± 404",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1119650,
            "range": "± 20807",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 240085,
            "range": "± 1281",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 133508,
            "range": "± 1522",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 91136,
            "range": "± 1071",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 28115,
            "range": "± 81",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 27188,
            "range": "± 601",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21929,
            "range": "± 559",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 242654,
            "range": "± 836",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 255053,
            "range": "± 2352",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 249106,
            "range": "± 2158",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 235706,
            "range": "± 3322",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23681,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 254454,
            "range": "± 3007",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2678692,
            "range": "± 127241",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 245264,
            "range": "± 2349",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 194103,
            "range": "± 7022",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 871192,
            "range": "± 9833",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 295976,
            "range": "± 2230",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 355677,
            "range": "± 2274",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 94973,
            "range": "± 327610",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 167048,
            "range": "± 74525",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 726599,
            "range": "± 22566",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 548306,
            "range": "± 7633",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 764,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 111,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 105,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 102,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 47,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 141,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 959,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 8576,
            "range": "± 83",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 803,
            "range": "± 29",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5e06fe7a7f89dc38537f5f8a45d30b331c023103",
          "message": "fix(shell): render popup after type-ahead drains (#125)",
          "timestamp": "2026-08-17T05:42:30+09:00",
          "tree_id": "02ff03bcc87432b3ff875764aede9ff5c1ed1abf",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/5e06fe7a7f89dc38537f5f8a45d30b331c023103"
        },
        "date": 1786913488664,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 6807,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 71337,
            "range": "± 415",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 886890,
            "range": "± 5971",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 222064,
            "range": "± 1756",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 111098,
            "range": "± 660",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 71404,
            "range": "± 706",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 21082,
            "range": "± 210",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 20731,
            "range": "± 190",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 15965,
            "range": "± 267",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 178212,
            "range": "± 2795",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 185662,
            "range": "± 1109",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 180990,
            "range": "± 1355",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 170289,
            "range": "± 1535",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 17614,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 186229,
            "range": "± 1100",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1939782,
            "range": "± 18997",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 179312,
            "range": "± 1006",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 136032,
            "range": "± 1183",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 704253,
            "range": "± 6130",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 233480,
            "range": "± 2296",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 271748,
            "range": "± 1031",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 74817,
            "range": "± 162737",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 134275,
            "range": "± 12127",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 602777,
            "range": "± 9958",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 425138,
            "range": "± 3653",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 544,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 85,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 73,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 71,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 49,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 104,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 720,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6428,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 633,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a69a4109abba6d34b512b8bb83cd4ad11cd92f30",
          "message": "fix(shell): avoid re-adding captured completion candidates (#127)\n\n* fix(shell): avoid re-adding captured completion candidates\n\n* fix(shell): preserve compsys match state\n\n* test(shell): cover captured completion state\n\n* ci: run completion state regression test\n\n* test(shell): isolate completion state zpty\n\n* fix(shell): forward transformed output probes",
          "timestamp": "2026-08-21T08:17:31+09:00",
          "tree_id": "f63851c8997c0df39908a785ac3d567cc5f30d9b",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/a69a4109abba6d34b512b8bb83cd4ad11cd92f30"
        },
        "date": 1787268411012,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9439,
            "range": "± 91",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 88456,
            "range": "± 300",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1127170,
            "range": "± 44641",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 239694,
            "range": "± 1605",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 132263,
            "range": "± 662",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 88860,
            "range": "± 280",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 27343,
            "range": "± 140",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 27468,
            "range": "± 1011",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21182,
            "range": "± 116",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 254919,
            "range": "± 2316",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 263582,
            "range": "± 1394",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 257598,
            "range": "± 4072",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 245993,
            "range": "± 1429",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 24634,
            "range": "± 177",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 264443,
            "range": "± 1696",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2742694,
            "range": "± 10913",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 251298,
            "range": "± 2250",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 196664,
            "range": "± 5248",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 862780,
            "range": "± 12719",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 303874,
            "range": "± 3618",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 331788,
            "range": "± 9117",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 91857,
            "range": "± 319731",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 163895,
            "range": "± 29723",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 763253,
            "range": "± 26529",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 572586,
            "range": "± 11187",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 727,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 116,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 94,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 89,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 51,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 845,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7508,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 837,
            "range": "± 4",
            "unit": "ns/iter"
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
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6f9373eebf7fc705a59353362d3e7f752496a2a8",
          "message": "chore(deps): bump frizbee from 0.9.0 to 0.11.0 (#110)\n\n* chore(deps): bump frizbee from 0.9.0 to 0.11.0\n\nBumps [frizbee](https://github.com/saghen/frizbee) from 0.9.0 to 0.11.0.\n- [Release notes](https://github.com/saghen/frizbee/releases)\n- [Changelog](https://github.com/saghen/frizbee/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/saghen/frizbee/compare/v0.9.0...v0.11.0)\n\n---\nupdated-dependencies:\n- dependency-name: frizbee\n  dependency-version: 0.11.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\n\n* fix(fuzzy): migrate to frizbee 0.11 API\n\n---------\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>\nCo-authored-by: oyoshot <oyoshot@gmail.com>",
          "timestamp": "2026-08-23T19:26:34+09:00",
          "tree_id": "ab4fcfbf50f5b57f0aa3eab79b6f8999d31f7319",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/6f9373eebf7fc705a59353362d3e7f752496a2a8"
        },
        "date": 1787481372950,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7990,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 73743,
            "range": "± 180",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 891893,
            "range": "± 8862",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 186048,
            "range": "± 2378",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 105588,
            "range": "± 2895",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 74763,
            "range": "± 487",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 26991,
            "range": "± 76",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 23768,
            "range": "± 107",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21331,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 185342,
            "range": "± 1838",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 186614,
            "range": "± 647",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 190479,
            "range": "± 671",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 178082,
            "range": "± 639",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 17426,
            "range": "± 448",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 186407,
            "range": "± 848",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1998382,
            "range": "± 11882",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 178088,
            "range": "± 1129",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 137539,
            "range": "± 893",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 724192,
            "range": "± 3319",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 250573,
            "range": "± 1007",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 273436,
            "range": "± 2775",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 71831,
            "range": "± 2923",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 130552,
            "range": "± 47370",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 588205,
            "range": "± 12177",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 403831,
            "range": "± 3107",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 645,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 101,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 80,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 77,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 52,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 51,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 111,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 741,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6618,
            "range": "± 94",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 623,
            "range": "± 1",
            "unit": "ns/iter"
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
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2fa526d28dde5202c3e1f699601451691b207500",
          "message": "chore(deps): bump actions/checkout from 6 to 7 (#107)\n\nBumps [actions/checkout](https://github.com/actions/checkout) from 6 to 7.\n- [Release notes](https://github.com/actions/checkout/releases)\n- [Changelog](https://github.com/actions/checkout/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/actions/checkout/compare/v6...v7)\n\n---\nupdated-dependencies:\n- dependency-name: actions/checkout\n  dependency-version: '7'\n  dependency-type: direct:production\n  update-type: version-update:semver-major\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-08-23T19:55:34+09:00",
          "tree_id": "bdf3e0b706239396bace7714cbba8836396e211a",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/2fa526d28dde5202c3e1f699601451691b207500"
        },
        "date": 1787483162434,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9556,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 95217,
            "range": "± 2184",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1141128,
            "range": "± 21179",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 242917,
            "range": "± 699",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 134749,
            "range": "± 650",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 92725,
            "range": "± 1264",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 33988,
            "range": "± 212",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 30320,
            "range": "± 321",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 27062,
            "range": "± 98",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 258028,
            "range": "± 2594",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 258641,
            "range": "± 941",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 261886,
            "range": "± 875",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 246701,
            "range": "± 4908",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 24091,
            "range": "± 101",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 258269,
            "range": "± 959",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2696999,
            "range": "± 7556",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 230636,
            "range": "± 2283",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 173790,
            "range": "± 3533",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 895069,
            "range": "± 3170",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 324023,
            "range": "± 1080",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 315229,
            "range": "± 1761",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 92108,
            "range": "± 5754",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 164535,
            "range": "± 47020",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 746757,
            "range": "± 8786",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 551413,
            "range": "± 5352",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 690,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 114,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 95,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 91,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 51,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 68,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 853,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7513,
            "range": "± 74",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 838,
            "range": "± 4",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ce7ac1d81043239a0e5f06c06635462e02f2572a",
          "message": "feat(abbr): support position-aware expansions (#129)\n\n* feat(abbr): offer expansions at any command-line position\n\n* fix(abbr): scope argument-position candidates\n\n* refactor(abbr): model position as when condition\n\n* fix(shell): accept single fallback candidate\n\n* fix(daemon): distinguish explicit empty candidates\n\n* fix(shell): merge abbreviations before single completion",
          "timestamp": "2026-08-24T09:28:24+09:00",
          "tree_id": "64401035ec8828def2982e1f72cb2a7dfde05cc5",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/ce7ac1d81043239a0e5f06c06635462e02f2572a"
        },
        "date": 1787531930325,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9824,
            "range": "± 111",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 92288,
            "range": "± 238",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1144488,
            "range": "± 16158",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 241286,
            "range": "± 2080",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 134074,
            "range": "± 447",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 93678,
            "range": "± 505",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 34849,
            "range": "± 523",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 31083,
            "range": "± 149",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 28311,
            "range": "± 100",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 238418,
            "range": "± 1825",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 239919,
            "range": "± 1249",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 242808,
            "range": "± 1361",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 229718,
            "range": "± 3929",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 22306,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 239610,
            "range": "± 1033",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2568941,
            "range": "± 35733",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 222448,
            "range": "± 1164",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 169736,
            "range": "± 2900",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 880471,
            "range": "± 6287",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 325870,
            "range": "± 4643",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 345010,
            "range": "± 1089",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 94633,
            "range": "± 4427",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 165488,
            "range": "± 66913",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 730140,
            "range": "± 20709",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 519767,
            "range": "± 5186",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 718,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 130,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 103,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 99,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 53,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 68,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 143,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 960,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 8592,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 802,
            "range": "± 4",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d82dee2e8039b09983f3682d7d384b67e7849b6f",
          "message": "feat(abbr): support command-context conditions (#130)",
          "timestamp": "2026-08-25T02:30:16+09:00",
          "tree_id": "9c313543bd4c53fac1d51bf3359efff7106cbf3c",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/d82dee2e8039b09983f3682d7d384b67e7849b6f"
        },
        "date": 1787593236061,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 8361,
            "range": "± 101",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 87540,
            "range": "± 593",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1079517,
            "range": "± 14467",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 256854,
            "range": "± 1585",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 134083,
            "range": "± 974",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 88465,
            "range": "± 1328",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 30256,
            "range": "± 624",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 26374,
            "range": "± 205",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 24370,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 216452,
            "range": "± 1605",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 217815,
            "range": "± 2938",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 221328,
            "range": "± 2891",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 204002,
            "range": "± 1007",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 20627,
            "range": "± 219",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 216700,
            "range": "± 1602",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2279370,
            "range": "± 72474",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 200841,
            "range": "± 1926",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 146228,
            "range": "± 757",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 834532,
            "range": "± 5316",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 307397,
            "range": "± 5210",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 321696,
            "range": "± 1086",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 87792,
            "range": "± 2951",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 156391,
            "range": "± 32442",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 707704,
            "range": "± 11424",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 484086,
            "range": "± 2174",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 593,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 99,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 84,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 81,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 47,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 55,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 121,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 843,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7503,
            "range": "± 41",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 737,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f2cfd75471f29f6e1cf341554002482e5a8ba5af",
          "message": "fix(completion): deduplicate native candidates (#131)",
          "timestamp": "2026-08-28T01:11:29+09:00",
          "tree_id": "c4d4e389af8152d9f8968dba2c07cd76ff78f729",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/f2cfd75471f29f6e1cf341554002482e5a8ba5af"
        },
        "date": 1787847714618,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9883,
            "range": "± 132",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 93341,
            "range": "± 368",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1137701,
            "range": "± 17892",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 240153,
            "range": "± 6744",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 134738,
            "range": "± 424",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 94089,
            "range": "± 12709",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 35163,
            "range": "± 82",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 31747,
            "range": "± 81",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 28570,
            "range": "± 121",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 252488,
            "range": "± 1432",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 253534,
            "range": "± 26423",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 257756,
            "range": "± 2844",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 242847,
            "range": "± 1622",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23365,
            "range": "± 114",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 254060,
            "range": "± 1601",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2678214,
            "range": "± 57884",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 222185,
            "range": "± 1218",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 168620,
            "range": "± 888",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 899119,
            "range": "± 21161",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 335187,
            "range": "± 2484",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 350857,
            "range": "± 4705",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 93977,
            "range": "± 5384",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 167115,
            "range": "± 107932",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 741880,
            "range": "± 6322",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 513660,
            "range": "± 4388",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 813,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 131,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 104,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 100,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 63,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 142,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 954,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 8546,
            "range": "± 593",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 804,
            "range": "± 2",
            "unit": "ns/iter"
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
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "521c2a3fd9b466425362c91400761da5d500c881",
          "message": "chore(deps): bump frizbee from 0.11.0 to 0.13.0 (#132)\n\nBumps [frizbee](https://github.com/saghen/frizbee) from 0.11.0 to 0.13.0.\n- [Release notes](https://github.com/saghen/frizbee/releases)\n- [Changelog](https://github.com/saghen/frizbee/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/saghen/frizbee/compare/v0.11.0...v0.13.0)\n\n---\nupdated-dependencies:\n- dependency-name: frizbee\n  dependency-version: 0.13.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-09-01T23:10:56+09:00",
          "tree_id": "a75248a9a11333d66f4e13a702dc42f25d231a33",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/521c2a3fd9b466425362c91400761da5d500c881"
        },
        "date": 1788272536464,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9643,
            "range": "± 144",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 93541,
            "range": "± 2715",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1169765,
            "range": "± 35833",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 243900,
            "range": "± 7257",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 135608,
            "range": "± 585",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 93659,
            "range": "± 350",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 34660,
            "range": "± 638",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 31097,
            "range": "± 104",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 27366,
            "range": "± 169",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 254442,
            "range": "± 5111",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 255818,
            "range": "± 6653",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 257918,
            "range": "± 1042",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 243680,
            "range": "± 1584",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23953,
            "range": "± 91",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 255890,
            "range": "± 4831",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2656516,
            "range": "± 46192",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 232448,
            "range": "± 1154",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 175082,
            "range": "± 635",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 925606,
            "range": "± 8882",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 334556,
            "range": "± 3768",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 314972,
            "range": "± 3554",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 93742,
            "range": "± 4378",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 166349,
            "range": "± 48892",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 783800,
            "range": "± 23387",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 548547,
            "range": "± 10244",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 718,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 116,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 94,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 22,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 47,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 67,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 138,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 874,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7722,
            "range": "± 97",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 841,
            "range": "± 4",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "beee104211fb1744f6ccbb6f43e8ed1ff16c0ed7",
          "message": "fix(shell): invalidate candidate cache between commands (#134)\n\n* fix(shell): invalidate candidate cache between commands\n\n* test(shell): wait for cache test prompt\n\n* test(shell): export cache test ZDOTDIR\n\n* test(shell): exercise cache key inside ZLE\n\n* fix(shell): avoid candidate cache line hook\n\n* test(shell): synchronize cache test with line init\n\n* test(shell): queue cache test input atomically\n\n* test(shell): isolate cache generation regression\n\n* fix(shell): invalidate cache for all accepted commands",
          "timestamp": "2026-09-02T13:00:34+09:00",
          "tree_id": "a7075a1183f772f6161cc7f6fd711d39a9629946",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/beee104211fb1744f6ccbb6f43e8ed1ff16c0ed7"
        },
        "date": 1788322251013,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9840,
            "range": "± 140",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 94018,
            "range": "± 277",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1161683,
            "range": "± 39360",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 241721,
            "range": "± 815",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 134841,
            "range": "± 14930",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 94822,
            "range": "± 469",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 35428,
            "range": "± 72",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 31497,
            "range": "± 58",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 28262,
            "range": "± 70",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 231488,
            "range": "± 1196",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 233847,
            "range": "± 1423",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 236716,
            "range": "± 3200",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 221531,
            "range": "± 685",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 21693,
            "range": "± 385",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 232905,
            "range": "± 1249",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2462680,
            "range": "± 40146",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 225038,
            "range": "± 1893",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 170625,
            "range": "± 907",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 898540,
            "range": "± 8394",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 330636,
            "range": "± 8375",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 347033,
            "range": "± 1189",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 94593,
            "range": "± 4766",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 167631,
            "range": "± 5889",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 754384,
            "range": "± 24397",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 524646,
            "range": "± 6096",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 715,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 113,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 102,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 98,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 46,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 142,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 960,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 8566,
            "range": "± 216",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 803,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "99c1823c189023c67d99fde9604e62ff365cdd96",
          "message": "perf(ci): reduce benchmark overhead without changing sampling (#135)\n\n* perf(ci): skip benchmark plot generation\n\n* perf(ci): isolate benchmark build cache\n\n* fix(ci): isolate criterion benchmark data",
          "timestamp": "2026-09-03T01:41:25+09:00",
          "tree_id": "81c106c52b21a3eda24b5206921d8842ebbde7a4",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/99c1823c189023c67d99fde9604e62ff365cdd96"
        },
        "date": 1788367848881,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9844,
            "range": "± 44",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 90418,
            "range": "± 3131",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1132717,
            "range": "± 21414",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 240744,
            "range": "± 1214",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 133319,
            "range": "± 2340",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 94678,
            "range": "± 601",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 35039,
            "range": "± 142",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 31453,
            "range": "± 85",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 28306,
            "range": "± 73",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 240927,
            "range": "± 1023",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 241021,
            "range": "± 2524",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 245930,
            "range": "± 4200",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 230569,
            "range": "± 2936",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 22469,
            "range": "± 261",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 241673,
            "range": "± 4909",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2571102,
            "range": "± 9450",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 224962,
            "range": "± 1401",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 172129,
            "range": "± 1234",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 897830,
            "range": "± 4723",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 327427,
            "range": "± 894",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 347273,
            "range": "± 1676",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 93776,
            "range": "± 4583",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 167928,
            "range": "± 87682",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 751083,
            "range": "± 14973",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 515343,
            "range": "± 4262",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 717,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 113,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 102,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 98,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 47,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 64,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 144,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 962,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 8479,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 803,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "28779492602c347ea0a7a67cdbef6d4909262035",
          "message": "perf(bench): measure candidate ingestion deduplication (#136)",
          "timestamp": "2026-09-04T03:38:15+09:00",
          "tree_id": "dcbafb24152fda62ca2636b78d1b6868847ee84c",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/28779492602c347ea0a7a67cdbef6d4909262035"
        },
        "date": 1788461276870,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9940,
            "range": "± 383",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 93660,
            "range": "± 450",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1145575,
            "range": "± 19025",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 239633,
            "range": "± 2483",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 133138,
            "range": "± 615",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 94271,
            "range": "± 292",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 34737,
            "range": "± 154",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 30938,
            "range": "± 91",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 28119,
            "range": "± 227",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 248235,
            "range": "± 2406",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 249746,
            "range": "± 2834",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 252981,
            "range": "± 2747",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 238738,
            "range": "± 3760",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23325,
            "range": "± 116",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 249873,
            "range": "± 2895",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2673121,
            "range": "± 24679",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 225712,
            "range": "± 1275",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 172877,
            "range": "± 1222",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 906355,
            "range": "± 17886",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 327480,
            "range": "± 1042",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 350590,
            "range": "± 1023",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 94621,
            "range": "± 4130",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 167245,
            "range": "± 83450",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 749952,
            "range": "± 24754",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 516111,
            "range": "± 3407",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 744,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 35,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 105,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 101,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 96,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 55,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 73,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 71,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 384929,
            "range": "± 2257",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 276871,
            "range": "± 2251",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 142,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 961,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 8499,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 805,
            "range": "± 6",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d7e1b4a9bd596ab48a0de9ea12e8fe970fb49ff5",
          "message": "fix(daemon): keep idle completion from blocking other panes (#137)",
          "timestamp": "2026-09-08T19:58:20+09:00",
          "tree_id": "209e7821ad6d5f01d74fc0df4ac2798c3b97ecb0",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/d7e1b4a9bd596ab48a0de9ea12e8fe970fb49ff5"
        },
        "date": 1788865643949,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7016,
            "range": "± 263",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 74729,
            "range": "± 3670",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 945709,
            "range": "± 28394",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 227382,
            "range": "± 6443",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 117020,
            "range": "± 4720",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76805,
            "range": "± 4044",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 25632,
            "range": "± 1178",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 22462,
            "range": "± 917",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 20349,
            "range": "± 818",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 183312,
            "range": "± 9249",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 185310,
            "range": "± 4808",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 188436,
            "range": "± 10240",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 173153,
            "range": "± 5015",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 17648,
            "range": "± 719",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 185847,
            "range": "± 5489",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1960547,
            "range": "± 49005",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 176224,
            "range": "± 9517",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 128085,
            "range": "± 5103",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 732274,
            "range": "± 19218",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 261097,
            "range": "± 8897",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 277403,
            "range": "± 8255",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 77720,
            "range": "± 3819",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 138099,
            "range": "± 31147",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 628292,
            "range": "± 23222",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 427956,
            "range": "± 12693",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 509,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 90,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 74,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 74,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 44,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 56,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 339990,
            "range": "± 9767",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 244111,
            "range": "± 8915",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 105,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 729,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6522,
            "range": "± 143",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 646,
            "range": "± 35",
            "unit": "ns/iter"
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
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "02d236c2dc7a7332a4b8b7d50839a49ed8b27d55",
          "message": "chore(deps): bump dirs from 6.0.0 to 7.0.0 (#138)\n\nBumps dirs from 6.0.0 to 7.0.0.\n\n---\nupdated-dependencies:\n- dependency-name: dirs\n  dependency-version: 7.0.0\n  dependency-type: direct:production\n  update-type: version-update:semver-major\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-09-12T19:13:43+09:00",
          "tree_id": "43a65916c8c27020f861f9e52e6a6765ba3b9c58",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/02d236c2dc7a7332a4b8b7d50839a49ed8b27d55"
        },
        "date": 1789208567089,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9626,
            "range": "± 64",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 89590,
            "range": "± 2901",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1162743,
            "range": "± 8022",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 242026,
            "range": "± 1557",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 134987,
            "range": "± 1474",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 93390,
            "range": "± 897",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 34205,
            "range": "± 341",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 30854,
            "range": "± 267",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 27322,
            "range": "± 130",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 258946,
            "range": "± 1908",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 259041,
            "range": "± 1890",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 261689,
            "range": "± 710",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 245833,
            "range": "± 1086",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 24258,
            "range": "± 178",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 260084,
            "range": "± 1250",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2713199,
            "range": "± 20734",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 230541,
            "range": "± 1547",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 175870,
            "range": "± 1977",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 919230,
            "range": "± 3860",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 330853,
            "range": "± 1765",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 317012,
            "range": "± 1407",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 91237,
            "range": "± 3230",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 163744,
            "range": "± 46319",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 766613,
            "range": "± 26705",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 551233,
            "range": "± 5024",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 694,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 112,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 95,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 39,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 53,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 75,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 69,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 378526,
            "range": "± 1584",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 283051,
            "range": "± 1127",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 857,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7595,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 844,
            "range": "± 4",
            "unit": "ns/iter"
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
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "abb5d7b6873944ac820ef2c7340a726c02ce72bb",
          "message": "chore(deps): bump clap from 4.6.6 to 4.6.7 (#143)\n\nBumps [clap](https://github.com/clap-rs/clap) from 4.6.6 to 4.6.7.\n- [Release notes](https://github.com/clap-rs/clap/releases)\n- [Changelog](https://github.com/clap-rs/clap/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/clap-rs/clap/compare/clap_complete-v4.6.6...clap_complete-v4.6.7)\n\n---\nupdated-dependencies:\n- dependency-name: clap\n  dependency-version: 4.6.7\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-05T22:16:22+09:00",
          "tree_id": "c1da1896fb6eade348ff3bd87fd7ad03ae95e197",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/abb5d7b6873944ac820ef2c7340a726c02ce72bb"
        },
        "date": 1793885098312,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 5232,
            "range": "± 114",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 65692,
            "range": "± 1243",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 786103,
            "range": "± 34517",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 225003,
            "range": "± 5310",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 102666,
            "range": "± 1407",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 66137,
            "range": "± 1326",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20233,
            "range": "± 579",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 16958,
            "range": "± 840",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 15378,
            "range": "± 1454",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 156498,
            "range": "± 9176",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 162933,
            "range": "± 4629",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 159867,
            "range": "± 7922",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 148415,
            "range": "± 3123",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 14631,
            "range": "± 157",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 155836,
            "range": "± 5362",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1660431,
            "range": "± 34854",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 162870,
            "range": "± 12988",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 121086,
            "range": "± 5313",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 641613,
            "range": "± 69909",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 180066,
            "range": "± 14267",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 209280,
            "range": "± 4033",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 58245,
            "range": "± 265827",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 102935,
            "range": "± 2286",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 487048,
            "range": "± 22860",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 419821,
            "range": "± 11524",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 427,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 57,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 51,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 18,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 23,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 252566,
            "range": "± 9997",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 157031,
            "range": "± 15979",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 70,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 518,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 4598,
            "range": "± 88",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 453,
            "range": "± 18",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "dbda22684182077ec93cba7ad26585d38e2447a6",
          "message": "feat(abbr): make Enter expansion optional and sort native candidates first (#148)\n\n* feat(abbr): expand command abbreviations on Enter optionally\n\nRemove the score-tie priority that put abbreviations ahead of native candidates. Add an opt-in Enter expansion path with safeguards for ZLE continuation input and explicit popup selections, including deferred Space acceptance. Cover the shell protocol, literal expansion, and real ZLE behavior.\n\n* fix(test): ignore insecure completion dirs in ZLE harness",
          "timestamp": "2026-11-05T22:27:04+09:00",
          "tree_id": "a091cc063520e63316c06c97e738e432b21427c8",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/dbda22684182077ec93cba7ad26585d38e2447a6"
        },
        "date": 1793885762157,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9325,
            "range": "± 225",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 100008,
            "range": "± 810",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1266382,
            "range": "± 30592",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 308509,
            "range": "± 1162",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 145251,
            "range": "± 1106",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 100117,
            "range": "± 5016",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 37099,
            "range": "± 316",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 33296,
            "range": "± 275",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 30539,
            "range": "± 127",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 250297,
            "range": "± 902",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 252146,
            "range": "± 6588",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 254652,
            "range": "± 19610",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 241563,
            "range": "± 531",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23671,
            "range": "± 129",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 250198,
            "range": "± 1126",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2606284,
            "range": "± 48404",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 269883,
            "range": "± 1300",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 209944,
            "range": "± 5834",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 982313,
            "range": "± 4096",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 346301,
            "range": "± 2461",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 340597,
            "range": "± 19797",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 77644,
            "range": "± 304260",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 149216,
            "range": "± 2299",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 726184,
            "range": "± 5059",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 706445,
            "range": "± 19177",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 603,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 108,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 93,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 86,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 45,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 352219,
            "range": "± 1142",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 241326,
            "range": "± 1460",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 132,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 850,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7529,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 844,
            "range": "± 38",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "adea13e59b816b9f3b75fc9fc99762e74f44b827",
          "message": "feat(dev): add disposable container shell environment (#140)\n\n* feat(dev): add disposable container shell environment\n\n* fix(dev): allow macOS hosts and synchronize PTY test startup\n\n* test(shell): capture failing PTY execution trace\n\n* test(shell): direct Zsh trace to diagnostic file\n\n* test(shell): give the PTY redraw test a capable terminal\n\n* test(shell): trace typeahead widget execution on failure\n\n* fix(test): register the stubbed completion widget in typeahead tests\n\n* test(shell): diagnose the remaining redraw failure\n\n* fix(test): drain PTY output while awaiting shell markers\n\n* fix(dev): share Cargo locks and bound native shell smoke tests",
          "timestamp": "2026-11-05T22:41:49+09:00",
          "tree_id": "8182bbbdcc00f4c071afa9d464527057146a94a8",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/adea13e59b816b9f3b75fc9fc99762e74f44b827"
        },
        "date": 1793886632755,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9422,
            "range": "± 48",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 99092,
            "range": "± 336",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1259498,
            "range": "± 21783",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 309307,
            "range": "± 1300",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 144030,
            "range": "± 589",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 99908,
            "range": "± 1580",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 36799,
            "range": "± 261",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 33432,
            "range": "± 412",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 31221,
            "range": "± 207",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 248514,
            "range": "± 868",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 250422,
            "range": "± 1396",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 253595,
            "range": "± 2163",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 240911,
            "range": "± 5248",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23769,
            "range": "± 147",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 249445,
            "range": "± 1915",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2597312,
            "range": "± 9858",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 269800,
            "range": "± 3290",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 205539,
            "range": "± 1449",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 999586,
            "range": "± 22204",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 345852,
            "range": "± 2998",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 341038,
            "range": "± 2120",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 76832,
            "range": "± 336373",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 149060,
            "range": "± 62610",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 728310,
            "range": "± 17624",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 701701,
            "range": "± 10766",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 679,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 108,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 92,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 85,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 348589,
            "range": "± 6671",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 239065,
            "range": "± 1212",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 132,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 843,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7517,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 842,
            "range": "± 4",
            "unit": "ns/iter"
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
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c2e7a8ac35e865f204786f0a5bdb0662b28368a4",
          "message": "chore(deps): bump unicode-width from 0.2.2 to 0.2.3 (#151)\n\nBumps [unicode-width](https://github.com/unicode-rs/unicode-width) from 0.2.2 to 0.2.3.\n- [Commits](https://github.com/unicode-rs/unicode-width/compare/v0.2.2...v0.2.3)\n\n---\nupdated-dependencies:\n- dependency-name: unicode-width\n  dependency-version: 0.2.3\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-06T16:06:09+09:00",
          "tree_id": "df07f521ec87e696b28656507dacfd1e13a4d7ec",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/c2e7a8ac35e865f204786f0a5bdb0662b28368a4"
        },
        "date": 1793949297538,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 8112,
            "range": "± 66",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 95494,
            "range": "± 1206",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1260973,
            "range": "± 15757",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 290003,
            "range": "± 1318",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 143931,
            "range": "± 8814",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 96277,
            "range": "± 379",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 33208,
            "range": "± 801",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 29554,
            "range": "± 430",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 25668,
            "range": "± 779",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 235336,
            "range": "± 1003",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 236077,
            "range": "± 1213",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 237970,
            "range": "± 11890",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 224196,
            "range": "± 580",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 22347,
            "range": "± 730",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 235921,
            "range": "± 873",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2520167,
            "range": "± 9868",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 216400,
            "range": "± 601",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 164938,
            "range": "± 2409",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 1144118,
            "range": "± 24824",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 345887,
            "range": "± 3792",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 320329,
            "range": "± 3646",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 100305,
            "range": "± 255635",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 174222,
            "range": "± 17841",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 891212,
            "range": "± 10914",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 539544,
            "range": "± 2236",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 600,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 100,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 81,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 76,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 18,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 378146,
            "range": "± 702",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 254359,
            "range": "± 7555",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 117,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 810,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7300,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 688,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3d9dfe1a5c7ceee70884eb7d3cc92d41d252d255",
          "message": "refactor(abbr): separate native shell context from portable Enter edits (#149)\n\n* refactor(abbr): move Enter expansion policy into Rust\n\nRead the opt-in setting from config.toml and make Rust decide syntax eligibility, replacement ranges, and selection exemptions from ZLE observations.\n\n* refactor(shell): skip disabled Enter work and bound selection state\n\nRead the TOML opt-in once at plugin initialization. Keep disabled Enter and popup paths free of abbreviation helper calls and selection tracking. Replace the edit journal with an opaque state updated by Rust, with failure preserving the original input.\n\n* refactor(abbr): keep editing sessions in the daemon\n\nReceive the TOML opt-in in the existing daemon handshake and exchange bounded framed observations over the Unix socket. Remove standalone settings and state helpers and shell-owned selection state. Preserve literal input on communication failure or lost sessions; Enter expansion now requires the daemon.\n\n* fix(abbr): preserve selection protection across retries and separators\n\nLatch communication failures until plugin reload and apply handshake settings only during initialization. Treat Zsh list operators as command boundaries when observing edits, while continuing to reject compound lines for expansion. Cover daemon retry with an unrecorded fallback choice and separator append/remove sequences.\n\n* perf(abbr): remove duplicate editing session requests\n\nObserve the resulting buffer within daemon acceptance and selection requests. Remove the redundant shell observations and the reset immediately after acceptance; retain line-init reset for fresh editing sessions. Verify request counts through the actual shell adapter.\n\n* fix(abbr): reject undecodable editing observations\n\nInvalidate the daemon editing session and return an explicit error when a framed observation cannot be decoded. Latch expansion off in the shell rather than silently acknowledging a lost selection. Cover invalid UTF-8 arguments and subsequent argument removal.\n\n* refactor(abbr): accept native verified command ranges\n\nRemove handwritten shell syntax classification from the shared engine. Have the Zsh adapter use its native lexer, completion context and reserved-word data to verify a whole command-word range, declining unsupported contexts. Exchange typed shell-neutral observations with protocol capability negotiation. Exercise the adapter inside real ZLE and document the cross-shell boundary.\n\n* refactor(shell): minimize Enter expansion integration\n\nReuse the existing completion widget in a context-only mode at the current cursor. Remove the dedicated widget, deliberate cursor movement, per-redraw observations, and duplicate send-break reset. Compare explicit choices only on selection and acceptance, preserving the same selected word within the input line. Negotiate context protocol v2 and cover candidate-state preservation and real interruption paths.\n\n* fix(shell): preserve literal aliases in Enter context queries\n\nEnable COMPLETE_ALIASES in a local scope around the native completion query and restore caller options immediately. Cover bare triggers, trailing whitespace, arguments, declined contexts, both caller option states, and actual command execution with a same-named alias.\n\n* fix(shell): keep command targets in parameter argument contexts\n\nUse native argument position and complete word coverage independently of the cursor completion category. Continue requiring command context at the first word. Cover variable arguments with and without trailing whitespace, aliases, and unsafe expression or declaration contexts in real ZLE.\n\n* fix(shell): reject substituted Enter command heads\n\n* fix(shell): query Enter context at the command word",
          "timestamp": "2026-11-06T21:46:37+09:00",
          "tree_id": "f4992f4ac2107d4c624515bf16180319c75baa3c",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/3d9dfe1a5c7ceee70884eb7d3cc92d41d252d255"
        },
        "date": 1793969749418,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7889,
            "range": "± 77",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 96528,
            "range": "± 780",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1186362,
            "range": "± 14129",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 325776,
            "range": "± 491",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 147181,
            "range": "± 342",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 96901,
            "range": "± 520",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 31522,
            "range": "± 207",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 28924,
            "range": "± 180",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 25906,
            "range": "± 238",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 225933,
            "range": "± 2182",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 227198,
            "range": "± 1038",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 230339,
            "range": "± 3303",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 215900,
            "range": "± 2895",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 20853,
            "range": "± 184",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 227152,
            "range": "± 1570",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2416689,
            "range": "± 13354",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 213499,
            "range": "± 2764",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 159539,
            "range": "± 1163",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 908342,
            "range": "± 2699",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 317410,
            "range": "± 2505",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 334304,
            "range": "± 1057",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 102700,
            "range": "± 137136",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 174987,
            "range": "± 2319",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 761517,
            "range": "± 6276",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 550861,
            "range": "± 17324",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 572,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 91,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 83,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 76,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 47,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 403160,
            "range": "± 1994",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 273418,
            "range": "± 3992",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 124,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 865,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7746,
            "range": "± 64",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 763,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "093fafeb2dc35f563bf0e116f69f0af088db6e27",
          "message": "fix(config): retain valid settings during hot reload (#152)",
          "timestamp": "2026-11-06T22:20:04+09:00",
          "tree_id": "45549cdc7a62d7ce4c99217da457090bdf8140cc",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/093fafeb2dc35f563bf0e116f69f0af088db6e27"
        },
        "date": 1793971755164,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9348,
            "range": "± 488",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 97602,
            "range": "± 2002",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1261069,
            "range": "± 20967",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 304819,
            "range": "± 1259",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 142546,
            "range": "± 658",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 98610,
            "range": "± 268",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 35977,
            "range": "± 176",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 32399,
            "range": "± 510",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 29901,
            "range": "± 191",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 248972,
            "range": "± 990",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 250763,
            "range": "± 1037",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 254023,
            "range": "± 4439",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 241174,
            "range": "± 745",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23664,
            "range": "± 273",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 249183,
            "range": "± 2834",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2637197,
            "range": "± 22087",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 264884,
            "range": "± 1924",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 201217,
            "range": "± 1934",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 972310,
            "range": "± 4538",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 337069,
            "range": "± 10196",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 335232,
            "range": "± 2273",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 77475,
            "range": "± 35171",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 148991,
            "range": "± 63150",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 725940,
            "range": "± 10268",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 694812,
            "range": "± 2959",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 633,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 92,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 89,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 80,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 349970,
            "range": "± 1916",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 241754,
            "range": "± 4345",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 132,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 849,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7508,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 838,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bc75b543610592d4e8cc57c6ed15bdf4e7b7747d",
          "message": "feat(daemon): refresh obsolete daemons without warm-start helpers (#153)\n\n* feat(daemon): refresh obsolete daemons without warm-start helpers\n\n* fix(shell): restore deferred widget aliases across plugin reloads\n\n* docs(shell): preserve checkout overrides during deferred startup\n\n* fix(daemon): unlink socket before closing its listener\n\n* fix(shell): resolve uncached executable names on Zsh 5.9",
          "timestamp": "2026-11-07T11:39:22+09:00",
          "tree_id": "0065415225ce7b013414c470020584d3b88926ec",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/bc75b543610592d4e8cc57c6ed15bdf4e7b7747d"
        },
        "date": 1794019688155,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9245,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 97858,
            "range": "± 1126",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1248993,
            "range": "± 11378",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 322698,
            "range": "± 3287",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 143584,
            "range": "± 522",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 98119,
            "range": "± 237",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 35727,
            "range": "± 207",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 32218,
            "range": "± 506",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 30126,
            "range": "± 226",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 251068,
            "range": "± 1066",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 251660,
            "range": "± 1137",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 254895,
            "range": "± 738",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 240776,
            "range": "± 1727",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23764,
            "range": "± 276",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 250071,
            "range": "± 7837",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2594277,
            "range": "± 14752",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 263785,
            "range": "± 1251",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 201352,
            "range": "± 993",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 968241,
            "range": "± 4892",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 331216,
            "range": "± 5685",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 333446,
            "range": "± 3193",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 75279,
            "range": "± 322976",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 144812,
            "range": "± 778",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 715446,
            "range": "± 4574",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 689034,
            "range": "± 2519",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 630,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 92,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 89,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 80,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 352931,
            "range": "± 1968",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 241841,
            "range": "± 1839",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 131,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 848,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7521,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 843,
            "range": "± 4",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6a5003222f5b2075583eafbde8dcb98569436d36",
          "message": "docs: clarify design principles and agent verification (#156)\n\n* docs: clarify design principles for shell integration\n\n* docs: make agent workflow and verification actionable\n\n* docs: remove CLAUDE.md symlink",
          "timestamp": "2026-11-07T18:36:33+09:00",
          "tree_id": "78ae34cb22efd6f74596596f32b4ba2403cafdcd",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/6a5003222f5b2075583eafbde8dcb98569436d36"
        },
        "date": 1794044677086,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 4818,
            "range": "± 47",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 57382,
            "range": "± 1248",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 675367,
            "range": "± 2640",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 180751,
            "range": "± 2112",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 87088,
            "range": "± 19116",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 57795,
            "range": "± 420",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 18968,
            "range": "± 757",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 16076,
            "range": "± 130",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 14922,
            "range": "± 59",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 152926,
            "range": "± 589",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 152061,
            "range": "± 4428",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 156066,
            "range": "± 1313",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 143253,
            "range": "± 805",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 14221,
            "range": "± 357",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 151668,
            "range": "± 3789",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1592143,
            "range": "± 71565",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 127619,
            "range": "± 470",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 97596,
            "range": "± 979",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 558844,
            "range": "± 21584",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 175939,
            "range": "± 9484",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 206176,
            "range": "± 3485",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 57791,
            "range": "± 232395",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 101740,
            "range": "± 3618",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 466423,
            "range": "± 4261",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 311672,
            "range": "± 3716",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 415,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 47,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 44,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 18,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 250957,
            "range": "± 3351",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 153356,
            "range": "± 977",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 70,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 513,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 4564,
            "range": "± 207",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 440,
            "range": "± 5",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "22abd6e53e481a60c8cdde5d03629beab5c227ea",
          "message": "fix(shell): preserve wrapped ZLE hooks on reload (#154)\n\n* fix(shell): preserve wrapped ZLE hooks on reload\n\n* fix(shell): reattach replaced ZLE hooks on reload\n\n* fix(shell): observe live hook dispatch across reloads\n\n* fix(shell): preserve standard hook registration after reload\n\n* fix(shell): isolate hook observations across recursive ZLE events\n\n* fix(shell): avoid duplicate hook dispatch after reload\n\n* fix(shell): observe ZLE dispatch before hook callbacks\n\n* fix(shell): keep hook observation idempotent on reload\n\n* test(shell): synchronize recursive edit recovery with line init",
          "timestamp": "2026-11-10T19:37:49+09:00",
          "tree_id": "50906925955546b6dc93232464135af12bb977c4",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/22abd6e53e481a60c8cdde5d03629beab5c227ea"
        },
        "date": 1794307609911,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7550,
            "range": "± 109",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 75962,
            "range": "± 525",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 902427,
            "range": "± 18164",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 207811,
            "range": "± 4180",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 104515,
            "range": "± 2471",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 77158,
            "range": "± 279",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 27902,
            "range": "± 194",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 24810,
            "range": "± 534",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 23010,
            "range": "± 299",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 180913,
            "range": "± 4143",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 181415,
            "range": "± 1553",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 186000,
            "range": "± 6132",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 172007,
            "range": "± 15129",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 17173,
            "range": "± 207",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 182831,
            "range": "± 2730",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1925086,
            "range": "± 48804",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 190725,
            "range": "± 1450",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 147782,
            "range": "± 1540",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 733498,
            "range": "± 4120",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 257969,
            "range": "± 11119",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 273023,
            "range": "± 1837",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 59503,
            "range": "± 203873",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 115695,
            "range": "± 6078",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 560646,
            "range": "± 6138",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 464809,
            "range": "± 3792",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 585,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 76,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 70,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 25,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 271883,
            "range": "± 2133",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 181798,
            "range": "± 1191",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 105,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 736,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6545,
            "range": "± 131",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 624,
            "range": "± 11",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4e25c5a5e70ec7664172b4546bc46c1d751b8616",
          "message": "feat(ui): enrich popup accents and selection feedback (#155)\n\n* feat(ui): accent fuzzy matches and pad popup rows\n\n* feat(ui): add selection marker and visible candidate range\n\n* docs(ui): add popup terminal capture\n\n* test: allow intentional typo rescue query in spell check\n\n* fix(ui): preserve normalized match origins and no-color emphasis\n\n* fix(ui): recover sparse fuzzy match highlights\n\n* fix(ui): preserve filtering mode for match highlights\n\n* fix(ui): validate complete Unicode match alignments",
          "timestamp": "2026-11-11T01:13:51+09:00",
          "tree_id": "ebf7dc6175f0de6d5aa64c12be0f2420ba9efdf2",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/4e25c5a5e70ec7664172b4546bc46c1d751b8616"
        },
        "date": 1794327755867,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7465,
            "range": "± 106",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 76685,
            "range": "± 2506",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 903235,
            "range": "± 4302",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 209935,
            "range": "± 473",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 105141,
            "range": "± 333",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76520,
            "range": "± 1951",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 27905,
            "range": "± 147",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 24910,
            "range": "± 148",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 23007,
            "range": "± 81",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 183220,
            "range": "± 959",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 184372,
            "range": "± 605",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 189044,
            "range": "± 3588",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 175672,
            "range": "± 869",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 17365,
            "range": "± 104",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 184260,
            "range": "± 647",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1952146,
            "range": "± 22027",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 192513,
            "range": "± 2900",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 148170,
            "range": "± 344",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 740374,
            "range": "± 6191",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 255233,
            "range": "± 1004",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 275187,
            "range": "± 592",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 59714,
            "range": "± 22673",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 116572,
            "range": "± 1432",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 563536,
            "range": "± 5330",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 470226,
            "range": "± 6804",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 584,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 78,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 62,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 270437,
            "range": "± 1489",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 182899,
            "range": "± 1165",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 106,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 731,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6536,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 624,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "22524677ee8e5c02cc89e8b359756e10acc2b35b",
          "message": "fix(shell): initialize Enter expansion after deferred loading (#159)",
          "timestamp": "2026-11-11T13:59:01+09:00",
          "tree_id": "1aa41e3c4056d31c67135cd3cc4890edf042e8ae",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/22524677ee8e5c02cc89e8b359756e10acc2b35b"
        },
        "date": 1794373696123,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7873,
            "range": "± 95",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 97117,
            "range": "± 401",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1182635,
            "range": "± 26351",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 326370,
            "range": "± 794",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 147233,
            "range": "± 712",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 97580,
            "range": "± 676",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 31884,
            "range": "± 249",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 28667,
            "range": "± 601",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 26312,
            "range": "± 275",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 220009,
            "range": "± 3313",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 221543,
            "range": "± 1325",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 223951,
            "range": "± 1804",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 207880,
            "range": "± 1316",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 20696,
            "range": "± 229",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 221185,
            "range": "± 4233",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2366727,
            "range": "± 10441",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 215700,
            "range": "± 788",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 160741,
            "range": "± 917",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 914271,
            "range": "± 3426",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 315891,
            "range": "± 4283",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 332295,
            "range": "± 2751",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 102542,
            "range": "± 132480",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 173486,
            "range": "± 41006",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 753136,
            "range": "± 4064",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 553419,
            "range": "± 1878",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 578,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 27,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 92,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 78,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 78,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 48,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 403112,
            "range": "± 799",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 275696,
            "range": "± 1455",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 124,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 864,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7741,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 763,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7e212ea04ce9bf656b9b95a24101f884aa010b3f",
          "message": "perf(shell): move daemon updates out of shell startup (#158)\n\n* perf(shell): move daemon updates and compilation out of startup\n\n* fix(shell): restore Enter expansion after daemon restart",
          "timestamp": "2026-11-11T17:29:14+09:00",
          "tree_id": "495a5dccad332a674e4495d3c42f93caf3608b95",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/7e212ea04ce9bf656b9b95a24101f884aa010b3f"
        },
        "date": 1794386321679,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9351,
            "range": "± 82",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 97685,
            "range": "± 1316",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1250050,
            "range": "± 29704",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 303144,
            "range": "± 2642",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 142546,
            "range": "± 1818",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 98587,
            "range": "± 767",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 35417,
            "range": "± 104",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 32217,
            "range": "± 115",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 29287,
            "range": "± 1764",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 245624,
            "range": "± 1282",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 250904,
            "range": "± 3385",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 256172,
            "range": "± 3996",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 241732,
            "range": "± 1169",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23264,
            "range": "± 82",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 246266,
            "range": "± 867",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2575785,
            "range": "± 30618",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 263938,
            "range": "± 3588",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 202102,
            "range": "± 1644",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 986752,
            "range": "± 7651",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 336252,
            "range": "± 3441",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 341965,
            "range": "± 895",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 75896,
            "range": "± 311849",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 149498,
            "range": "± 43382",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 735418,
            "range": "± 7787",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 681864,
            "range": "± 3825",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 612,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 28,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 90,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 85,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 79,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 46,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 352281,
            "range": "± 4954",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 241998,
            "range": "± 1988",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 133,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 847,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7512,
            "range": "± 66",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 842,
            "range": "± 15",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bab5f858de1c585f73fe7cbba5dc03f2137ccb18",
          "message": "fix(completion): prefer abbreviations over commands while preserving path priority (#160)",
          "timestamp": "2026-11-11T22:30:18+09:00",
          "tree_id": "7ff9017239ddddc609e45687c6847f3c2f45f1b2",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/bab5f858de1c585f73fe7cbba5dc03f2137ccb18"
        },
        "date": 1794404379346,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9367,
            "range": "± 215",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 98352,
            "range": "± 1107",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1269504,
            "range": "± 21922",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 311161,
            "range": "± 6430",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 143779,
            "range": "± 3169",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 98653,
            "range": "± 3450",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 35778,
            "range": "± 852",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 32878,
            "range": "± 184",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 29913,
            "range": "± 146",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 252659,
            "range": "± 9955",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 254640,
            "range": "± 1954",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 258731,
            "range": "± 1600",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 245221,
            "range": "± 1176",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23739,
            "range": "± 119",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 252986,
            "range": "± 5752",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2682552,
            "range": "± 92027",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 268287,
            "range": "± 5507",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 204333,
            "range": "± 1305",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 988173,
            "range": "± 23741",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 340560,
            "range": "± 1862",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 333563,
            "range": "± 5212",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 78226,
            "range": "± 331378",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 147924,
            "range": "± 28086",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 722838,
            "range": "± 17661",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 699729,
            "range": "± 6559",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 637,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 90,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 85,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 79,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 354710,
            "range": "± 2218",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 242806,
            "range": "± 3989",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 132,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 846,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7514,
            "range": "± 106",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 840,
            "range": "± 17",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "49840d056ea538ae551154a06c4d3055c5504318",
          "message": "perf(shell)!: load the Zsh adapter from installed files (#161)",
          "timestamp": "2026-11-12T11:20:29+09:00",
          "tree_id": "c5e867370b524c69b35339802a8277099820ad92",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/49840d056ea538ae551154a06c4d3055c5504318"
        },
        "date": 1794450595468,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 8161,
            "range": "± 84",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 95244,
            "range": "± 568",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1274809,
            "range": "± 19902",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 292357,
            "range": "± 2364",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 144544,
            "range": "± 1041",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 96513,
            "range": "± 725",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 32416,
            "range": "± 136",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 29224,
            "range": "± 302",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 25244,
            "range": "± 432",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 234257,
            "range": "± 1045",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 234361,
            "range": "± 876",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 237188,
            "range": "± 1753",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 222327,
            "range": "± 3406",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 21446,
            "range": "± 225",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 233167,
            "range": "± 1217",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2541226,
            "range": "± 18929",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 215133,
            "range": "± 1415",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 163575,
            "range": "± 472",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 1158602,
            "range": "± 10551",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 343130,
            "range": "± 6575",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 324875,
            "range": "± 2729",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 100476,
            "range": "± 136653",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 175109,
            "range": "± 3741",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 897730,
            "range": "± 28818",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 539455,
            "range": "± 6939",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 619,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 98,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 76,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 71,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 380884,
            "range": "± 3091",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 263081,
            "range": "± 6250",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 117,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 811,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7301,
            "range": "± 35",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 687,
            "range": "± 4",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a433c09854cb1151b1507b90c7b36cecc290a0a0",
          "message": "feat(completion): make candidate kind priority configurable (#162)",
          "timestamp": "2026-11-12T11:39:47+09:00",
          "tree_id": "c8d8439ae43b32f89fffece3ec61fb75163d9902",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/a433c09854cb1151b1507b90c7b36cecc290a0a0"
        },
        "date": 1794451732841,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7548,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 76149,
            "range": "± 1013",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 900413,
            "range": "± 24348",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 211359,
            "range": "± 11315",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 104245,
            "range": "± 636",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 76816,
            "range": "± 2972",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 27831,
            "range": "± 233",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 24785,
            "range": "± 404",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 23128,
            "range": "± 315",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 185298,
            "range": "± 1844",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 186377,
            "range": "± 8563",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 190718,
            "range": "± 1279",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 177293,
            "range": "± 4668",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 17519,
            "range": "± 107",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 186195,
            "range": "± 1738",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1997925,
            "range": "± 23749",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 192591,
            "range": "± 3171",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 152674,
            "range": "± 3721",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 738368,
            "range": "± 5880",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 257107,
            "range": "± 7101",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 274150,
            "range": "± 12735",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 59323,
            "range": "± 260744",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 116208,
            "range": "± 178540",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 564566,
            "range": "± 20881",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 466618,
            "range": "± 4608",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 601,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 23,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 75,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 62,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 273219,
            "range": "± 9374",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 182855,
            "range": "± 1967",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 106,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 735,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6527,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 624,
            "range": "± 16",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2948b67fd8820081485eded1ff94b0550fa7d2e5",
          "message": "fix(shell): preserve prompt after terminal interruption (#164)",
          "timestamp": "2026-11-12T23:13:46+09:00",
          "tree_id": "132926d4a01d61c11bf84c624ac21c870222927c",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/2948b67fd8820081485eded1ff94b0550fa7d2e5"
        },
        "date": 1794493383734,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 9402,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 97829,
            "range": "± 1257",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1288457,
            "range": "± 21786",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 314606,
            "range": "± 4200",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 143444,
            "range": "± 1060",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 99219,
            "range": "± 1282",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 35337,
            "range": "± 196",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 31746,
            "range": "± 148",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 29304,
            "range": "± 262",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 252416,
            "range": "± 1950",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 253789,
            "range": "± 3399",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 257697,
            "range": "± 9466",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 243998,
            "range": "± 2346",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 24015,
            "range": "± 180",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 253654,
            "range": "± 2273",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2657457,
            "range": "± 33218",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 268162,
            "range": "± 3583",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 206227,
            "range": "± 1739",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 1010509,
            "range": "± 21074",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 338928,
            "range": "± 1654",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 337659,
            "range": "± 2306",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 74679,
            "range": "± 324336",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 148506,
            "range": "± 1017",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 731775,
            "range": "± 4950",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 728595,
            "range": "± 6376",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 631,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 90,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 85,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 80,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 353532,
            "range": "± 2324",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 242581,
            "range": "± 2503",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 131,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 845,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7512,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 843,
            "range": "± 4",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8db8fa755be2dde2fc6d8d500115d5601ae5a271",
          "message": "feat(abbreviation): add optional expansion on Space (#165)\n\n* feat(abbreviation): add optional expansion on Space\n\n* test(shell): isolate Unicode fixtures and synchronize popup cancellation\n\n* test(shell): wait for native readers before terminal interrupts\n\n* fix(shell): clear stale popup after Space expansion\n\n* fix(fuzzy): simplify smart-case guard for Clippy 1.100",
          "timestamp": "2026-11-13T12:26:19+09:00",
          "tree_id": "966d8f26d88a174af176b8dc68f8b4808f0b7b03",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/8db8fa755be2dde2fc6d8d500115d5601ae5a271"
        },
        "date": 1794540937339,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 4842,
            "range": "± 100",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 57151,
            "range": "± 2504",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 668364,
            "range": "± 43498",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 158501,
            "range": "± 6860",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 85241,
            "range": "± 1085",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 57836,
            "range": "± 2782",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 19987,
            "range": "± 190",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 16689,
            "range": "± 608",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 15144,
            "range": "± 181",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 164180,
            "range": "± 8155",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 166370,
            "range": "± 10117",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 171034,
            "range": "± 7135",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 155985,
            "range": "± 15184",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 15721,
            "range": "± 552",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 167063,
            "range": "± 3251",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1751750,
            "range": "± 117175",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 122373,
            "range": "± 3440",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 92860,
            "range": "± 3127",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 553443,
            "range": "± 7365",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 181539,
            "range": "± 4017",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 218692,
            "range": "± 9633",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 63995,
            "range": "± 308467",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 109453,
            "range": "± 3347",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 503214,
            "range": "± 15860",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 271743,
            "range": "± 17044",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 463,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 50,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 15,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 47,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 44,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 19,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 24,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 269357,
            "range": "± 19924",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 166817,
            "range": "± 7663",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 76,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 559,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 4924,
            "range": "± 393",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 473,
            "range": "± 5",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bb446021d57cec652ceb795d28f16c5d58a3d755",
          "message": "fix(shell): preserve widget ownership across reloads (#169)",
          "timestamp": "2026-11-14T12:35:41+09:00",
          "tree_id": "0268185cf48c5c2353c64d1d837527e017dc5187",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/bb446021d57cec652ceb795d28f16c5d58a3d755"
        },
        "date": 1794627899268,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 8782,
            "range": "± 66",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 83678,
            "range": "± 1015",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1034321,
            "range": "± 20128",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 193424,
            "range": "± 2559",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 116096,
            "range": "± 2686",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 84075,
            "range": "± 1011",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 33262,
            "range": "± 248",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 29732,
            "range": "± 962",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 27739,
            "range": "± 333",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 246499,
            "range": "± 1867",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 248658,
            "range": "± 2057",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 252508,
            "range": "± 1126",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 239019,
            "range": "± 4616",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23310,
            "range": "± 124",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 248867,
            "range": "± 3212",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2608820,
            "range": "± 30528",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 204868,
            "range": "± 1215",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 156821,
            "range": "± 1399",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 829328,
            "range": "± 3671",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 318409,
            "range": "± 3495",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 315860,
            "range": "± 3534",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 75285,
            "range": "± 302685",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 144143,
            "range": "± 35439",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 714403,
            "range": "± 5218",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 468135,
            "range": "± 7830",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 621,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 84,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 79,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 32,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 48,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 356120,
            "range": "± 2409",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 244328,
            "range": "± 1358",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 132,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 849,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7546,
            "range": "± 111",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 844,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d32168b54087725e4ba6d1d6734a1d58712c487e",
          "message": "ci(deps): auto-merge compatible minor updates (#170)",
          "timestamp": "2026-11-14T04:12:46Z",
          "tree_id": "eff9daac3ba66128e25d578d22393709a584ae0c",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/d32168b54087725e4ba6d1d6734a1d58712c487e"
        },
        "date": 1794630096153,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7129,
            "range": "± 48",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 67926,
            "range": "± 430",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 783644,
            "range": "± 3888",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 156182,
            "range": "± 689",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 91300,
            "range": "± 1078",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 68915,
            "range": "± 2037",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 26648,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 23448,
            "range": "± 136",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21680,
            "range": "± 74",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 192290,
            "range": "± 4218",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 192958,
            "range": "± 1048",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 197796,
            "range": "± 4082",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 184469,
            "range": "± 6146",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 18266,
            "range": "± 132",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 193163,
            "range": "± 1353",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2052978,
            "range": "± 11783",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 162686,
            "range": "± 564",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 127044,
            "range": "± 2579",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 662298,
            "range": "± 27059",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 246222,
            "range": "± 1444",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 270311,
            "range": "± 1921",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 60088,
            "range": "± 213944",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 114635,
            "range": "± 152828",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 558586,
            "range": "± 6653",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 359036,
            "range": "± 1082",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 598,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 78,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 29,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 286017,
            "range": "± 5691",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 191574,
            "range": "± 1200",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 106,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 730,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6545,
            "range": "± 197",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 622,
            "range": "± 3",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9682dd3211b1060678371d96bda0853c023d7423",
          "message": "perf(bench): measure Zsh startup with a native Rust harness (#171)\n\n* perf(bench): measure Zsh startup with a native Rust harness\n\n* perf(bench): use safe Rust PTY libraries\n\n* fix(bench): handle delayed key workload startup",
          "timestamp": "2026-11-15T00:18:37+09:00",
          "tree_id": "eef4ea90c9855f0253c911912bd9ea0e4ac81592",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/9682dd3211b1060678371d96bda0853c023d7423"
        },
        "date": 1794670048782,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7459,
            "range": "± 57",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 70496,
            "range": "± 1933",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 814144,
            "range": "± 6942",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 155469,
            "range": "± 3737",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 96893,
            "range": "± 755",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 71199,
            "range": "± 394",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 26668,
            "range": "± 228",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 23511,
            "range": "± 213",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21610,
            "range": "± 252",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 189352,
            "range": "± 2393",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 191228,
            "range": "± 2193",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 195319,
            "range": "± 840",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 182061,
            "range": "± 1073",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 17927,
            "range": "± 171",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 190229,
            "range": "± 1012",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2028414,
            "range": "± 5579",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 172357,
            "range": "± 1106",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 136877,
            "range": "± 454",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 673791,
            "range": "± 3824",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 246146,
            "range": "± 3938",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 270081,
            "range": "± 3971",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 58662,
            "range": "± 199321",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 114689,
            "range": "± 1420",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 557929,
            "range": "± 3665",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 377230,
            "range": "± 9228",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 638,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 78,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 273798,
            "range": "± 2011",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 185098,
            "range": "± 1112",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 107,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 732,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6543,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 622,
            "range": "± 6",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3da56b98192b91e327192a90d8308206b7f43e4d",
          "message": "refactor(shell): clarify shared edit transport state (#172)",
          "timestamp": "2026-11-15T12:16:31+09:00",
          "tree_id": "d1553d410f00d8c3330297abcd1e934d7da7364e",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/3da56b98192b91e327192a90d8308206b7f43e4d"
        },
        "date": 1794713141504,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 5611,
            "range": "± 54",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 63635,
            "range": "± 315",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 795916,
            "range": "± 2153",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 177591,
            "range": "± 731",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 93266,
            "range": "± 285",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 63892,
            "range": "± 167",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 22606,
            "range": "± 70",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 20455,
            "range": "± 50",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 18184,
            "range": "± 97",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 171005,
            "range": "± 730",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 172691,
            "range": "± 834",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 173460,
            "range": "± 1420",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 165170,
            "range": "± 639",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 16061,
            "range": "± 80",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 173793,
            "range": "± 1814",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1894343,
            "range": "± 11254",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 134481,
            "range": "± 984",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 101530,
            "range": "± 656",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 626392,
            "range": "± 1747",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 245332,
            "range": "± 4255",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 250037,
            "range": "± 547",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 75587,
            "range": "± 126209",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 128595,
            "range": "± 1356",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 566281,
            "range": "± 6877",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 313868,
            "range": "± 895",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 425,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 90,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 79,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 303914,
            "range": "± 3829",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 202157,
            "range": "± 2168",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 668,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 5955,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 533,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "699afc9bc1e867981d64cd4a174276e56485cc2a",
          "message": "perf(shell): batch large completion candidate capture (#173)",
          "timestamp": "2026-11-15T21:14:59+09:00",
          "tree_id": "2da3bd77d5c45b2da6a3729b7e4cca05d36f6074",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/699afc9bc1e867981d64cd4a174276e56485cc2a"
        },
        "date": 1794745436838,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7453,
            "range": "± 139",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 70212,
            "range": "± 964",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 812738,
            "range": "± 13980",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 156348,
            "range": "± 3053",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 96804,
            "range": "± 1205",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 71436,
            "range": "± 449",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 26567,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 23645,
            "range": "± 175",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21758,
            "range": "± 769",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 187172,
            "range": "± 5951",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 187616,
            "range": "± 1954",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 192169,
            "range": "± 1022",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 177973,
            "range": "± 16562",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 17638,
            "range": "± 138",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 187689,
            "range": "± 4527",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1998495,
            "range": "± 16648",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 162718,
            "range": "± 713",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 127368,
            "range": "± 1538",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 673659,
            "range": "± 15449",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 245616,
            "range": "± 1302",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 271128,
            "range": "± 5498",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 58660,
            "range": "± 191886",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 115473,
            "range": "± 67594",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 557072,
            "range": "± 6736",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 361880,
            "range": "± 12512",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 598,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 78,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 62,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 272571,
            "range": "± 7450",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 184631,
            "range": "± 5592",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 106,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 734,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6534,
            "range": "± 148",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 622,
            "range": "± 4",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "933b78b4d854617527e7793a8e4f9915d7928c12",
          "message": "fix: harden hex decoding and popup rendering with Kani proofs (#177)\n\n* test: add bolero for tests that double as Kani proofs\n\nHarnesses written with bolero::check!() run against random inputs under cargo test and against every input under cargo kani --tests. Register cfg(kani) so the proof attributes pass the unexpected_cfgs lint, and document how to run Kani with a memory cap, since the solver can exhaust memory.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* fix(protocol): reject malformed hex without panicking\n\ndecode_hex_bytes sliced the input string two bytes at a time, so an even-length token whose pair boundary fell inside a multi-byte character panicked. It also accepted a sign, decoding \"+f\" as 0x0f. Decode on bytes and accept only hex digits.\n\nKani proves, for every input of up to 6 bytes, that decoding succeeds exactly for non-empty even-length hex digits, and that digit values match char::to_digit for all 256 bytes. The round trip through encode_hex_bytes stays a randomized test because the solver runs out of memory on it.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* fix(ui): saturate popup geometry instead of overflowing\n\nPopup::compute added u16 values without checks and truncated display widths with as u16. Oversized candidates or a cursor row of u16::MAX panicked in debug builds and wrapped in release builds. Compute widths in usize and saturate when narrowing.\n\nExtract the placement arithmetic into Popup::place. Kani proves for every input that it does not panic, that the popup stays within the right edge and the maximum width, and that it stays above the bottom edge when the cursor is on screen and the popup height fits the terminal.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* ci: run Kani proof harnesses on Linux\n\ncargo test only runs the harnesses against random inputs, so a regression that reintroduces unchecked arithmetic can pass CI. Run cargo kani --tests in its own job. Pin the Kani version because each release is tied to one nightly toolchain, and cap the solver's address space so a harness that blows up fails instead of exhausting the runner.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* ci: use the latest Kani release\n\nNothing bumps a pinned Kani version automatically, and the proofs are small enough that a release that breaks them is cheap to follow up on. A new release can therefore change this job's result on an unrelated change.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* test: tighten proof harnesses to check exact results\n\nReview found both proofs weaker than their names. The hex harness checked only acceptance and length, so swapping the nibbles passed; it now checks every decoded byte. The placement harness checked only an upper bound on width, so narrowing with a wrapping cast passed; it now checks width and height against their definitions.\n\nLead the docs with the memory-capped Kani command, and correct the claim that kani::unwind bounds the input: it bounds loop iterations.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* fix(ui): keep render coordinates within what MoveTo can encode\n\nTwo render paths still added u16 coordinates without checks. A filter text 65535 columns wide overflowed the cursor column right after popup placement succeeded, and a clear request near row 65535 overflowed the row. Both panicked in debug builds and wrapped in release builds. crossterm's MoveTo also adds one to each coordinate, so u16::MAX itself is not encodable.\n\nSaturate the filter cursor column, and clear only rows up to the last addressable one.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Fable 5.2 <noreply@anthropic.com>",
          "timestamp": "2026-11-27T01:52:48+09:00",
          "tree_id": "8ade79d9e6078b6c2d2c93e6d0a518b6a11ab85b",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/933b78b4d854617527e7793a8e4f9915d7928c12"
        },
        "date": 1795712532137,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7186,
            "range": "± 68",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 67628,
            "range": "± 427",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 792737,
            "range": "± 5365",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 154860,
            "range": "± 2002",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 91265,
            "range": "± 429",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 68445,
            "range": "± 410",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 26503,
            "range": "± 252",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 23433,
            "range": "± 238",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21573,
            "range": "± 167",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 186518,
            "range": "± 1849",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 187778,
            "range": "± 1433",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 192253,
            "range": "± 3030",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 178999,
            "range": "± 991",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 17836,
            "range": "± 99",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 187539,
            "range": "± 779",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2007416,
            "range": "± 11187",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 164310,
            "range": "± 4223",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 128866,
            "range": "± 408",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 663751,
            "range": "± 4461",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 244098,
            "range": "± 1060",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 270788,
            "range": "± 1361",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 58335,
            "range": "± 234126",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 114327,
            "range": "± 55690",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 553898,
            "range": "± 7737",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 358062,
            "range": "± 3746",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 587,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 78,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 62,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 275890,
            "range": "± 1670",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 185982,
            "range": "± 984",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 106,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 734,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6531,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 623,
            "range": "± 6",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "566b59bf6ae7baaae7a67eba8a38ad4077399008",
          "message": "refactor(app): extract viewport state and prove its invariant (#178)\n\n* refactor(app): extract viewport state and prove its invariant\n\nSelection and scroll position move from App into a small Viewport type whose operations take the list length and window size. App delegates to it, so the logic is unchanged apart from page_down, which now saturates instead of overflowing for a window size near usize::MAX.\n\nscroll_offset and max_visible become private with read accessors, so code outside App can no longer break the invariant. The daemon lowered max_visible by writing the field; it now calls App::cap_max_visible, which computes the same value and re-clamps the viewport.\n\nKani proves over every usize that each operation keeps a valid state valid, that the visible window always holds min(len, max_visible) rows, and that clamp restores validity after any change of length or window size. A randomized test drives operation sequences mixed with list changes and resizes.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* refactor(app): close the remaining ways to bypass the viewport invariant\n\nReview found the proofs did not yet cover App. filtered_indices was a public field, so a caller could shorten the list without resetting the viewport and make visible_candidate_indices slice out of range. It is now private with a read accessor.\n\nThe daemon lowered max_visible to a value App had already set: every call site passes the term_rows App was built or resized with. Drop that write, and the extra clamp it gained in the previous commit, and rename cap_viewport_and_scroll to scroll_for_popup. cap_max_visible remains for one test.\n\nTighten the harnesses: validity now requires a window of at least one row, the clamp proof checks that the selection stays on its row or moves to the last row, reset joins the proved operations, and the randomized run repairs its draw so that most inputs reach the assertions.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Fable 5.2 <noreply@anthropic.com>",
          "timestamp": "2026-11-27T02:23:36+09:00",
          "tree_id": "b959726c6a9a74490134a78925ba34f51179557f",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/566b59bf6ae7baaae7a67eba8a38ad4077399008"
        },
        "date": 1795714330357,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 4749,
            "range": "± 103",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 55488,
            "range": "± 1050",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 632144,
            "range": "± 19420",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 147974,
            "range": "± 3898",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 82229,
            "range": "± 1368",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 54182,
            "range": "± 1046",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 19772,
            "range": "± 199",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 16071,
            "range": "± 376",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 14401,
            "range": "± 334",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 159150,
            "range": "± 9857",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 159463,
            "range": "± 4262",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 165386,
            "range": "± 4780",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 149418,
            "range": "± 5674",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 14287,
            "range": "± 321",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 153292,
            "range": "± 2494",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1647247,
            "range": "± 84377",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 113481,
            "range": "± 3795",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 87068,
            "range": "± 5145",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 529028,
            "range": "± 14173",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 172236,
            "range": "± 3960",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 206088,
            "range": "± 6689",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 58182,
            "range": "± 246855",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 104086,
            "range": "± 82673",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 469925,
            "range": "± 9408",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 253589,
            "range": "± 10159",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 443,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 47,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 15,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 44,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 18,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 23,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 247556,
            "range": "± 8649",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 153321,
            "range": "± 3149",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 71,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 519,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 4588,
            "range": "± 185",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 444,
            "range": "± 8",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "61fe94bb26e550a922041f4d9a9bd317af5e5cc9",
          "message": "refactor: replace unsafe libc FFI with safe wrappers (#179)\n\n* refactor: drop unsafe from locking, tests, and benches\n\nUse std File::try_lock for the daemon lifecycle lock (still flock with\nLOCK_EX | LOCK_NB on Unix), rustix for killing test process groups, and\nConfig::load_from in the reload benchmark instead of mutating\nXDG_CONFIG_HOME. The daemon's reload path already calls load_from, so the\nbenchmark measures the same work.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* refactor(client): replace libc FFI with safe wrappers\n\nThe popup session client hand-rolled sigaction, errno preservation,\npipe/fcntl, select, read, and termios calls through libc. Replace them\nwith crates already in the dependency graph:\n\n- signal-hook's self-pipe for SIGWINCH (SA_RESTART, errno preserved,\n  chains to the previous handler) over a nonblocking UnixStream pair\n- filedescriptor::poll for readiness, which falls back to select(2) on\n  macOS where poll(2) does not support terminal devices\n- rustix::termios for raw mode and its restoration\n- std File for opening and reading /dev/tty\n\nNo new crates enter Cargo.lock. The dev-only filedescriptor entry is\ndropped now that it is a regular dependency.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-27T02:42:06+09:00",
          "tree_id": "fdffe01b09ccb8a9df90b714dda7d82857d8c787",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/61fe94bb26e550a922041f4d9a9bd317af5e5cc9"
        },
        "date": 1795715430972,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 4731,
            "range": "± 97",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 53639,
            "range": "± 636",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 625359,
            "range": "± 25074",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 147336,
            "range": "± 2130",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 80075,
            "range": "± 1084",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 54261,
            "range": "± 3228",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 18696,
            "range": "± 1861",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 15561,
            "range": "± 765",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 14320,
            "range": "± 641",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 155080,
            "range": "± 2195",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 154681,
            "range": "± 4734",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 157805,
            "range": "± 2842",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 145224,
            "range": "± 3651",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 14484,
            "range": "± 787",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 152683,
            "range": "± 11615",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1649576,
            "range": "± 70630",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 113296,
            "range": "± 2382",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 87286,
            "range": "± 1370",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 524598,
            "range": "± 24546",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 173618,
            "range": "± 3827",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 213388,
            "range": "± 8865",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 58154,
            "range": "± 253371",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 102414,
            "range": "± 141710",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 489233,
            "range": "± 24720",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 256930,
            "range": "± 6441",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 441,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 49,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 46,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 17,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 42,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 19,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 25,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 261488,
            "range": "± 4016",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 162200,
            "range": "± 3502",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 74,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 540,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 4833,
            "range": "± 276",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 466,
            "range": "± 31",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "36d149541a70e547c92f15b90b44171c8cf82d53",
          "message": "ci: check pull requests into any base branch (#188)\n\nThe workflows ran only for pull requests into main, so stacked pull\nrequests and those into an integration branch had no tests on Linux or\nmacOS and no Kani proofs. Benchmark results are still stored only from\npushes to main.\n\nCo-authored-by: Claude Fable 5.2 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T11:06:16+09:00",
          "tree_id": "d16480de24af299d76f9901377363f2e56a57faa",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/36d149541a70e547c92f15b90b44171c8cf82d53"
        },
        "date": 1795832158256,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 5622,
            "range": "± 48",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 63369,
            "range": "± 428",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 797697,
            "range": "± 3864",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 175721,
            "range": "± 970",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 93784,
            "range": "± 308",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 63651,
            "range": "± 283",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 22372,
            "range": "± 228",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 19868,
            "range": "± 166",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 18406,
            "range": "± 137",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 162666,
            "range": "± 753",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 163463,
            "range": "± 3034",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 166371,
            "range": "± 1969",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 154475,
            "range": "± 541",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 15112,
            "range": "± 75",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 163068,
            "range": "± 2509",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1790835,
            "range": "± 19891",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 134807,
            "range": "± 529",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 99726,
            "range": "± 505",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 632012,
            "range": "± 2784",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 244883,
            "range": "± 2452",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 253301,
            "range": "± 1335",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 75641,
            "range": "± 196298",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 127749,
            "range": "± 33525",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 555067,
            "range": "± 5273",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 315972,
            "range": "± 1384",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 413,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 88,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 67,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 24,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 295465,
            "range": "± 1429",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 195481,
            "range": "± 954",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 667,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 5961,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 533,
            "range": "± 4",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8525a6c14dbf4864256e42287e612e0c5cafc50c",
          "message": "fix(ui): show no popup when the terminal is too small for it (#181)\n\n* fix(ui): show no popup when the terminal is too small for it\n\nThe popup needs the cursor line, its frame and one candidate: 4 rows and 3 columns. In a smaller terminal the renderer drew the frame outside the terminal, and when the popup fit neither below nor above the cursor it was drawn from row 0, over the cursor line.\n\nApp::popup_fits now gates every path that draws. While typing, no popup is shown. On Tab the daemon still inserts a single candidate and otherwise answers no_candidates, so the shell runs native completion through its existing fallback. A resize that leaves no room ends the session as a cancel. This replaces four max_visible() == 0 checks that could never be true.\n\nThe scroll calculation duplicated in the daemon and ensure_space becomes Popup::scroll_to_fit. Kani proves that in any terminal a popup fits, scrolling by that amount places the popup directly below the cursor and inside the terminal. A PTY-driven test covers a 3-row terminal with real ZLE, with and without the daemon.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* fix(ui): require a readable popup width and skip work in small terminals\n\nRaise the minimum terminal width from 3 to 7 columns: narrower popups showed only blanks or an ellipsis instead of a candidate.\n\nReturn early from the redraw hook when no popup fits. The shell could not tell \"no room\" from \"no cached candidates\", so every keystroke at argument position repeated the cursor query, the daemon requests and candidate gathering for nothing. The engine check stays authoritative.\n\nAdd a PTY test that shrinks the terminal under an open popup session, and run the small-terminal test for a narrow terminal as well.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* fix(ui): require 8 columns and tighten the small-terminal tests\n\nAt 7 columns a shortened candidate could still show only an ellipsis when it started with a double-width character. Require 8 columns, derived from the frame, the row padding and three content cells.\n\nCheck the terminal size in the redraw hook before the type-ahead branch, so a paste in a too-small terminal no longer wraps self-insert for a popup that cannot appear.\n\nThe resize test waited a fixed time before shrinking and could pass without an open session. Wait for the session's first frame instead, and also shrink the width. Cover the smallest terminal that fits, where a popup must still appear. Make the proof assert that a row needing the minimum content width gets it.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* refactor: scroll after the fit check and share the popup PTY driver\n\nsetup_session computed the scroll before handle_complete decided whether a popup would be drawn, so scroll_for_popup needed its own fit check. Scroll after that decision and drop the check.\n\nThe two new PTY tests repeated their launch code and their zsh driver. Move them to run_popup_script and tests/support/popup_pty.zsh.\n\nPin the size limit that the Zsh adapter repeats to the engine's constants, so the two cannot drift apart unnoticed.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Fable 5.2 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T11:29:11+09:00",
          "tree_id": "ec44d903f92bac6d7f220f2730fc90d80310a16a",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/8525a6c14dbf4864256e42287e612e0c5cafc50c"
        },
        "date": 1795833518707,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 8705,
            "range": "± 130",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 83414,
            "range": "± 3292",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1030824,
            "range": "± 21347",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 193922,
            "range": "± 1941",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 117025,
            "range": "± 1674",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 85182,
            "range": "± 344",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 34044,
            "range": "± 135",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 30713,
            "range": "± 159",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 27166,
            "range": "± 380",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 242964,
            "range": "± 2086",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 245216,
            "range": "± 8377",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 248098,
            "range": "± 2835",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 235548,
            "range": "± 2370",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23249,
            "range": "± 238",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 244509,
            "range": "± 2160",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2585019,
            "range": "± 15416",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 207026,
            "range": "± 2488",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 158601,
            "range": "± 4140",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 831172,
            "range": "± 30333",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 321293,
            "range": "± 2674",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 317195,
            "range": "± 4927",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 76346,
            "range": "± 308706",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 145329,
            "range": "± 68686",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 718576,
            "range": "± 12040",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 469641,
            "range": "± 4416",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 628,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 96,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 85,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 80,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 32,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 43,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 357988,
            "range": "± 2519",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 245726,
            "range": "± 1230",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 131,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 849,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7501,
            "range": "± 61",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 840,
            "range": "± 3",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ebf31249d25897a28619d96c4e5c707691bdd783",
          "message": "fix(shell): let redraw hooks registered after the plugin always run (#190)\n\n* fix(shell): let redraw hooks registered after the plugin always run\n\nadd-zle-hook-widget stops at the first callback that returns non-zero. _zacrs_line_pre_redraw returned 1 whenever the text before the cursor was unchanged, because a bare return passed on the status of the failed comparison. Redraw hooks that another plugin registered later were then skipped: after the last key of a paste, after an edit behind the cursor, and after a widget that leaves the buffer alone.\n\nMove the body to _zacrs_auto_popup and make the registered hook return 0.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* test(shell): wait for the later redraw hook before comparing\n\nThe comparison could run while the redraw after the last probe was still between the two hooks, which failed on macOS CI. A skipped redraw never catches up, so polling for equality cannot hide one.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* test(shell): wait for each redraw before sending more keys\n\nThe redraw hook test sent keys while the plugin was still reading the terminal's reply to its cursor query. Under CPU load those keys were taken for the reply and lost, and the test timed out. Wait until the later hook has seen each state before sending the next key.\n\nCreate the hook logs up front so a failure prints its diagnostic, and state next to the hook registration that callbacks must return 0.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Fable 5.2 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T13:19:11+09:00",
          "tree_id": "d3f5301aafc664a613f9cbfd50fddab04ded33f8",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/ebf31249d25897a28619d96c4e5c707691bdd783"
        },
        "date": 1795840106345,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 5990,
            "range": "± 55",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 66997,
            "range": "± 872",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 837754,
            "range": "± 11074",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 188497,
            "range": "± 3529",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 99456,
            "range": "± 1632",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 68465,
            "range": "± 778",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 23592,
            "range": "± 580",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 21085,
            "range": "± 419",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 19583,
            "range": "± 242",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 177269,
            "range": "± 2062",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 181092,
            "range": "± 1699",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 183855,
            "range": "± 2866",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 168289,
            "range": "± 2425",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 16453,
            "range": "± 351",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 175425,
            "range": "± 2982",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1928923,
            "range": "± 26978",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 142537,
            "range": "± 2829",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 106071,
            "range": "± 2443",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 647586,
            "range": "± 50650",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 249105,
            "range": "± 9034",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 262060,
            "range": "± 7844",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 77770,
            "range": "± 12338",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 131103,
            "range": "± 23819",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 567667,
            "range": "± 15917",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 333945,
            "range": "± 7935",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 450,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 92,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 70,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 24,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 67,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 304948,
            "range": "± 6592",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 201201,
            "range": "± 3697",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 98,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 687,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6094,
            "range": "± 111",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 553,
            "range": "± 7",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cb5225544fdd9ea6afcb76826c2b4486ac5f60c9",
          "message": "refactor(completion): build candidates and kind order in one place (#195)\n\nNative candidates, eligible abbreviations, and the position-resolved kind\norder were assembled separately in daemon render, daemon complete, and\nthe CLI render fallback. #194 had to patch all three to fix argument\nordering, and a caller could still pass the unresolved kind order.\n\nAdd `CompletionSet`, which decides abbreviation eligibility and ranking\nfor the same cursor position and builds the `App` itself, so callers can\nno longer skip the position-resolved order. Share the abbreviation to\ncandidate conversion through `From<&Abbreviation>`. No behavior change.\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T13:39:23+09:00",
          "tree_id": "1431ea1872c4168db8920177ba5a4ccdde342bef",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/cb5225544fdd9ea6afcb76826c2b4486ac5f60c9"
        },
        "date": 1795841314801,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7262,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 67906,
            "range": "± 328",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 787698,
            "range": "± 4731",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 154613,
            "range": "± 688",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 91361,
            "range": "± 636",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 68934,
            "range": "± 4356",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 26383,
            "range": "± 133",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 23293,
            "range": "± 206",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21546,
            "range": "± 274",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 186375,
            "range": "± 5540",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 186875,
            "range": "± 843",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 191289,
            "range": "± 2331",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 178076,
            "range": "± 964",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 17722,
            "range": "± 296",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 186824,
            "range": "± 2303",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1993796,
            "range": "± 8402",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 162223,
            "range": "± 772",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 125721,
            "range": "± 1031",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 661758,
            "range": "± 26387",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 247523,
            "range": "± 1478",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 271501,
            "range": "± 2326",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 58812,
            "range": "± 219388",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 114447,
            "range": "± 958",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 555865,
            "range": "± 16811",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 359748,
            "range": "± 2100",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 600,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 75,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 65,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 37,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 272424,
            "range": "± 1285",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 184923,
            "range": "± 1394",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 107,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 736,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6529,
            "range": "± 176",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 623,
            "range": "± 5",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9b80dae18f7b47ee049ab6bd1c10c1ae9986758c",
          "message": "feat(ui): move the popup selection with Ctrl-N and Ctrl-P (#197)\n\nCtrl-N and Ctrl-P ended the popup session and went to Zsh, so users\nwith Emacs or fzf habits lost the popup instead of moving through it.\nThey now select the next and previous candidate, like Down and Up.\n\nDocument the popup keys and the existing [keybindings] table, which\nhad no documentation.\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T14:15:20+09:00",
          "tree_id": "bad7d1bd1dd08cb71b28ac3a0dd1f1c92adbe7a0",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/9b80dae18f7b47ee049ab6bd1c10c1ae9986758c"
        },
        "date": 1795843468777,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 5641,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 64094,
            "range": "± 307",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 798700,
            "range": "± 2045",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 175365,
            "range": "± 634",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 93856,
            "range": "± 313",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 63911,
            "range": "± 174",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 22660,
            "range": "± 58",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 20167,
            "range": "± 97",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 18326,
            "range": "± 120",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 165576,
            "range": "± 691",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 167632,
            "range": "± 667",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 171031,
            "range": "± 1372",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 159376,
            "range": "± 698",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 15519,
            "range": "± 81",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 166135,
            "range": "± 1290",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1842089,
            "range": "± 9629",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 134693,
            "range": "± 414",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 99049,
            "range": "± 393",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 628163,
            "range": "± 3581",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 247678,
            "range": "± 1359",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 258222,
            "range": "± 1290",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 76128,
            "range": "± 122517",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 129115,
            "range": "± 29565",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 552460,
            "range": "± 26448",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 316615,
            "range": "± 1565",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 420,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 88,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 67,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 24,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 297514,
            "range": "± 766",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 197852,
            "range": "± 807",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 94,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 667,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 5973,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 533,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0b43ba45816a084bc04e0cb24676b85d6824e227",
          "message": "test(shell): release interrupts that zsh leaves pending (#198)\n\nZsh can take a terminal interrupt after its last check and before it blocks on the next key. It then acts on it only once more input arrives, and a test that sent Ctrl-C and waits for the next line times out. This is what failed on main as waiting for ready = \"2\" and \"45\".\n\nThe abbreviation and shell/tests scripts now send a second interrupt when the normal wait runs out. It reaches zsh while it is blocked and makes it act at once, also in a search minibuffer or a recursive edit, where a key does not. popup_lifecycle.zsh takes the probe-key remedy already on refactor/completion-providers unchanged, so that branch merges cleanly.\n\nCo-authored-by: Claude Fable 5.2 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T14:30:07+09:00",
          "tree_id": "f33b22e17d2134ccf0935a2fd5b57fff3227cc0d",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/0b43ba45816a084bc04e0cb24676b85d6824e227"
        },
        "date": 1795844424518,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7449,
            "range": "± 168",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 85847,
            "range": "± 286",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1068761,
            "range": "± 16941",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 252348,
            "range": "± 1345",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 129921,
            "range": "± 536",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 88016,
            "range": "± 450",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 30286,
            "range": "± 183",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 26812,
            "range": "± 129",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 24656,
            "range": "± 262",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 220726,
            "range": "± 1685",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 223594,
            "range": "± 6145",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 228313,
            "range": "± 2685",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 212636,
            "range": "± 1511",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 20824,
            "range": "± 169",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 225300,
            "range": "± 2225",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2420749,
            "range": "± 17071",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 178497,
            "range": "± 2001",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 131859,
            "range": "± 1380",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 835365,
            "range": "± 4611",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 310219,
            "range": "± 4436",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 335471,
            "range": "± 5661",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 103143,
            "range": "± 147702",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 175256,
            "range": "± 2393",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 763554,
            "range": "± 11718",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 425877,
            "range": "± 3279",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 583,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 92,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 78,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 72,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 48,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 403291,
            "range": "± 1580",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 272732,
            "range": "± 3066",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 125,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 899,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7820,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 767,
            "range": "± 4",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1f5e82914a54b8394e5008d8051e5c3414566ec2",
          "message": "fix(shell): read whole daemon popup frames (#199)\n\n`_zacrs_daemon_draw_atomic` read the frame with a single `sysread` and\npassed the frame length to `-c`, which names a count variable rather\nthan a length. One sysread performs a single read(2) of at most 8 KiB,\nso frames larger than that were cut off. Long paths highlight every\ntyped character with escape sequences, which easily exceeds 8 KiB; the\ntruncated frame left the cursor inside the popup and ZLE then redrew\nthe edit line over it.\n\nRead until exactly tty_len bytes have arrived, without reading past\nthe frame, and drop a partial frame as before. Each read times out\nafter 1 s so that a stalled daemon falls back instead of blocking ZLE.\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T14:40:58+09:00",
          "tree_id": "806563bc73521ab84b7abbcbe147c49b7bcef050",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/1f5e82914a54b8394e5008d8051e5c3414566ec2"
        },
        "date": 1795845012034,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 5633,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 64111,
            "range": "± 407",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 805120,
            "range": "± 2788",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 176994,
            "range": "± 768",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 95201,
            "range": "± 269",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 64027,
            "range": "± 574",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 22488,
            "range": "± 83",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 20468,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 18420,
            "range": "± 105",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 167850,
            "range": "± 1022",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 167832,
            "range": "± 1040",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 170027,
            "range": "± 1090",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 158458,
            "range": "± 792",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 15688,
            "range": "± 120",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 164822,
            "range": "± 1184",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1844632,
            "range": "± 25444",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 136240,
            "range": "± 1952",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 99513,
            "range": "± 336",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 624684,
            "range": "± 4915",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 247329,
            "range": "± 5485",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 254051,
            "range": "± 740",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 76524,
            "range": "± 128228",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 128052,
            "range": "± 19120",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 557261,
            "range": "± 4290",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 316469,
            "range": "± 2227",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 420,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 88,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 67,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 24,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 296631,
            "range": "± 635",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 197533,
            "range": "± 642",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 666,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 5957,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 531,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b36e484bf7a9a167e12a18d35a3c05a9d62326cf",
          "message": "feat(ui): show path candidates without their shared parent directory (#201)\n\nPath candidates repeated the parent directory that every candidate\nshares, which the popup title already shows, so long paths left no room\nfor the names and were cut off. Like Zsh's own listing, file and\ndirectory rows now omit that directory. Selecting a candidate still\ninserts the full path, and filtering still matches it.\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T15:54:11+09:00",
          "tree_id": "14ef30ff14940b6876f1b283db6edadcf08b2eaf",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/b36e484bf7a9a167e12a18d35a3c05a9d62326cf"
        },
        "date": 1795849383121,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7174,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 67762,
            "range": "± 484",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 798106,
            "range": "± 4463",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 154587,
            "range": "± 798",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 91472,
            "range": "± 537",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 68945,
            "range": "± 381",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 26493,
            "range": "± 65",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 23583,
            "range": "± 98",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21573,
            "range": "± 139",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 183404,
            "range": "± 2670",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 184430,
            "range": "± 696",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 188747,
            "range": "± 973",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 175294,
            "range": "± 1378",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 17612,
            "range": "± 181",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 184352,
            "range": "± 916",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1967197,
            "range": "± 17140",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 163995,
            "range": "± 663",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 127960,
            "range": "± 833",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 667251,
            "range": "± 13139",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 246548,
            "range": "± 4048",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 271398,
            "range": "± 1830",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 58918,
            "range": "± 211014",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 115215,
            "range": "± 2903",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 562898,
            "range": "± 5561",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 360923,
            "range": "± 9900",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 582,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 24,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 75,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 23,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 66,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 26,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 62,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 22,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 30,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 39,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 43,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 271846,
            "range": "± 1487",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 185209,
            "range": "± 2381",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 106,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 739,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6613,
            "range": "± 81",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 643,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "17f0d61397ef8c51e12600d3a896de1e8833a558",
          "message": "feat(completion): order empty queries by compsys group (#203)\n\n* feat(completion): keep the completion system's order for empty queries\n\nWith an empty query, candidates of the same kind were sorted by length\nand then text. After `git `, that put short but rarely used commands\nsuch as gc, mv, svn and var ahead of add, branch and checkout, and lost\nthe grouping that Zsh's completion system provides.\n\nSort empty queries by kind priority alone with a stable sort, so each\nkind keeps the order of its source: compsys groups for native\ncandidates and the configuration file for abbreviations. Nonempty\nqueries are unchanged.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* fix(shell): sort captured matches the way compsys would\n\nCompsys sorts the matches of each compadd call unless they go to an\nunsorted group (-V) or the call passes -o nosort. Capturing with -O\nskipped that sort, so with an empty query the popup showed matches in\nthe order completion functions passed them. Command names after a pipe\nappeared in hash order.\n\nApply the same sort to each captured call, including numeric and\nreverse orders, and sort command names in the gather fallback.\nSorting 3,700 command names adds about 1.5 ms to candidate capture.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* Revert \"fix(shell): sort captured matches the way compsys would\"\n\nThis reverts commit 7269bb70eefa5cfc5ad09bc39baa8722ca2db51c.\n\n* feat(completion): order empty queries by compsys group\n\nSorting captured matches in the shell could not reproduce compsys:\ncompsys sorts whole groups that several compadd calls may fill, and\nranking belongs in the engine.\n\nThe Zsh adapter now tags each captured match with its compsys group,\nnumbered in order of creation, and marks groups that compsys leaves\nunsorted (-V or -o nosort) with \"keep\". These are two optional\ncandidate columns. With an empty query the engine orders candidates\nby kind, then group, then text, and keeps the source order in groups\nmarked \"keep\". Candidates without group information sort by text\nwithin their kind, and abbreviations keep the configuration order.\n\nOption parsing stops at the first match, honours only the first -o,\nand takes a separate -o word only when it is a valid order list.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* fix(completion): honour compsys sort orders and group identity\n\nReview of the group ordering found three gaps:\n- A repeated -o did not consume its order word, so a later -V was\n  read as a match and the call landed in the default group.\n- Compsys keeps groups with the same name but another order apart,\n  but the key held only the name, so the first call fixed the order.\n- Groups sorted with -o numeric or -o reverse were sorted by text.\n\nThe order column now carries \"keep\", or any of \"numeric\" and\n\"reverse\", and is part of the group key. The engine sorts numeric\ngroups with digit runs compared by value and reverses reverse groups.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T16:31:39+09:00",
          "tree_id": "2a189e7a9e40afbfe2718ace539fbbd6cf8108d0",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/17f0d61397ef8c51e12600d3a896de1e8833a558"
        },
        "date": 1795851637467,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 5681,
            "range": "± 48",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 64118,
            "range": "± 212",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 801697,
            "range": "± 2860",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 203629,
            "range": "± 332",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 94318,
            "range": "± 269",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 64362,
            "range": "± 181",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 23218,
            "range": "± 60",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 20666,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 18905,
            "range": "± 135",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 169272,
            "range": "± 1185",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 170405,
            "range": "± 1062",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 172391,
            "range": "± 1028",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 160822,
            "range": "± 1063",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 15763,
            "range": "± 124",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 169407,
            "range": "± 821",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1863032,
            "range": "± 17129",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 137322,
            "range": "± 739",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 100914,
            "range": "± 544",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 636756,
            "range": "± 1183",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 250041,
            "range": "± 866",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 250445,
            "range": "± 1109",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 75891,
            "range": "± 127761",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 127817,
            "range": "± 1720",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 556145,
            "range": "± 13846",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 337856,
            "range": "± 1427",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 405,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 93,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 72,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 24,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 303585,
            "range": "± 627",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 205909,
            "range": "± 440",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 663,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 5932,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 475,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "76144bfacd3f70fa7d73ea732c5a75127fa476bf",
          "message": "fix(shell): keep popup geometry until the frame is drawn (#205)\n\nThe daemon render header was parsed straight into the _zacrs_popup_*\ngeometry before the frame was read. When the read then failed,\n_zacrs_clear_popup cleared the new popup's rows, which were never\ndrawn, and left the popup on screen. The resize redraw likewise passed\nthe replaced globals as the previous popup, and it kept using a daemon\nwhose draw had failed.\n\nParse the header into staged values and record them as the popup on\nscreen only after the frame is drawn. The draw then clears the visible\npopup from the globals, so callers no longer pass the previous geometry,\nand the never-used selective clear is removed. Clearing skips rows past\na shrunk terminal, which a terminal would otherwise apply to its last\nrow. A failed resize redraw now marks the daemon unavailable, as the\nother callers do.\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T16:52:09+09:00",
          "tree_id": "11b89eccba45f3a8fccfc63658a0fb861039475f",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/76144bfacd3f70fa7d73ea732c5a75127fa476bf"
        },
        "date": 1795852861558,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7389,
            "range": "± 113",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 70262,
            "range": "± 407",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 809506,
            "range": "± 4958",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 205472,
            "range": "± 2414",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 94762,
            "range": "± 631",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 70919,
            "range": "± 891",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 27009,
            "range": "± 149",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 24270,
            "range": "± 65",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21887,
            "range": "± 499",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 183854,
            "range": "± 1117",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 185009,
            "range": "± 1114",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 189733,
            "range": "± 6875",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 178090,
            "range": "± 1046",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 17691,
            "range": "± 169",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 184264,
            "range": "± 1163",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2026526,
            "range": "± 24069",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 164200,
            "range": "± 2276",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 131458,
            "range": "± 968",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 675763,
            "range": "± 3583",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 253204,
            "range": "± 1468",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 271174,
            "range": "± 5654",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 59115,
            "range": "± 251847",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 115670,
            "range": "± 1082",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 564055,
            "range": "± 4060",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 408357,
            "range": "± 7265",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 586,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 78,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 280790,
            "range": "± 2144",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 191195,
            "range": "± 964",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 106,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 738,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6610,
            "range": "± 59",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 644,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fc6875732c819cf540001982b61186de4cd37b6f",
          "message": "fix(ui): keep the right border of popups at the terminal edge (#208)\n\n* fix(ui): keep the right border of popups at the terminal edge\n\nNear the right edge, a popup is moved left until it ends in the last\ncolumn. Each frame row cleared the rest of the line after drawing its\nright border. With the cursor waiting to wrap in the last column, the\nclear started at the border and erased it, so the right side of the\nframe was missing.\n\nClear the line from the popup column before drawing each row instead.\nThe same cells are cleared as before, and the result no longer depends\non whether the engine's terminal width is current.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test(ui): replay popup frames at the right edge on a screen model\n\nReplace the byte-order check with the screen-replay tests from #207. They\ncheck that the right column of a popup at the edge keeps its border, both\nwhen the popup is moved left to the edge and when it is placed there, and\nthat a popup with room to its right still clears an earlier, wider frame.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test(ui): model the pending wrap in the popup screen replay\n\nThe screen model kept the cursor in the last column but let the next\ncharacter overwrite it. A real terminal moves that character to the\nstart of the next row, so a stray character after a border would\ncorrupt the row below. Track the pending wrap, clear it on cursor\nmoves, and test the model itself.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T17:09:10+09:00",
          "tree_id": "35461d7b6111533b1024f452ad0c99d2d3163825",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/fc6875732c819cf540001982b61186de4cd37b6f"
        },
        "date": 1795853909917,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 8675,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 85047,
            "range": "± 963",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1030217,
            "range": "± 19383",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 259421,
            "range": "± 2365",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 118194,
            "range": "± 621",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 86309,
            "range": "± 544",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 34334,
            "range": "± 196",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 30704,
            "range": "± 356",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 28350,
            "range": "± 405",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 249812,
            "range": "± 2345",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 252505,
            "range": "± 2522",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 255632,
            "range": "± 3306",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 241692,
            "range": "± 1824",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23461,
            "range": "± 211",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 250438,
            "range": "± 1594",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2626463,
            "range": "± 30106",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 207640,
            "range": "± 2125",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 158090,
            "range": "± 988",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 839453,
            "range": "± 6432",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 335490,
            "range": "± 10858",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 316852,
            "range": "± 2393",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 74933,
            "range": "± 349048",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 146823,
            "range": "± 41136",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 738660,
            "range": "± 8578",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 537042,
            "range": "± 15761",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 627,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 93,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 84,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 80,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 57,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 52,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 369679,
            "range": "± 3183",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 255116,
            "range": "± 1232",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 134,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 863,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7714,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 801,
            "range": "± 6",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "58e3257c8ee11b66cba1ae7a53b0b4d11621c085",
          "message": "fix(ui): clear stale frames on both sides of a redrawn popup (#210)\n\nEach popup row cleared the line from the popup column onward before it\nwas drawn. Near the right edge a narrower frame starts further right,\nso the left part of a wider frame stayed on screen. Paging through a\npopup at the edge left fragments of every earlier frame to the left of\nthe current one.\n\nClear each popup row whole before drawing it. The popup already owns\nits rows: closing it clears them whole too.\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T17:28:39+09:00",
          "tree_id": "89f0a62dfb33ad8eabe1d167016ff3b90fb50c02",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/58e3257c8ee11b66cba1ae7a53b0b4d11621c085"
        },
        "date": 1795855073745,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 5714,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 63927,
            "range": "± 357",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 806235,
            "range": "± 2849",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 206474,
            "range": "± 920",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 94082,
            "range": "± 441",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 64310,
            "range": "± 320",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 22797,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 22947,
            "range": "± 138",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 26193,
            "range": "± 173",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 174151,
            "range": "± 714",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 175886,
            "range": "± 1084",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 179169,
            "range": "± 657",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 181627,
            "range": "± 1059",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 16238,
            "range": "± 108",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 175768,
            "range": "± 1233",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1937525,
            "range": "± 12257",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 135496,
            "range": "± 826",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 101435,
            "range": "± 1699",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 630085,
            "range": "± 2259",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 244285,
            "range": "± 720",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 256984,
            "range": "± 1182",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 78431,
            "range": "± 156269",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 128578,
            "range": "± 20037",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 558655,
            "range": "± 4477",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 337501,
            "range": "± 1520",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 434,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 93,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 71,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 24,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 310209,
            "range": "± 6654",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 211351,
            "range": "± 3239",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 668,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 5969,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 478,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e26d33c002efd2e2f91524b5eab94a5746329c37",
          "message": "perf(ui): emphasize adjacent matches as one run (#212)\n\nHighlight ranges come one per matched character, and each range was\nprinted with its own color and bold sequences. A typed prefix matches\ncharacter by character, so a popup for a long word grew several-fold:\n10 rows of a 38-character word took 10.3 KB instead of 1.5 KB.\n\nPrint adjacent ranges as one emphasized run. Ranges past the ellipsis of\na shortened candidate are still dropped before merging, so the shown\npart of a cut run stays emphasized.\n\nThe large-frame PTY test relied on per-character highlighting to exceed\none 8 KiB read, so any smaller render broke it. It now caps each read at\n256 bytes, so an ordinary frame takes several reads whatever the\nrenderer emits.\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T18:02:29+09:00",
          "tree_id": "bf84773f66fbf587eb627d87e82b2fc2ae1f57b5",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/e26d33c002efd2e2f91524b5eab94a5746329c37"
        },
        "date": 1795857094299,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 5787,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 64318,
            "range": "± 355",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 795207,
            "range": "± 3340",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 206687,
            "range": "± 416",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 93660,
            "range": "± 341",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 64035,
            "range": "± 245",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 22553,
            "range": "± 84",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 22486,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 25949,
            "range": "± 152",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 174080,
            "range": "± 720",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 175766,
            "range": "± 806",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 179587,
            "range": "± 1227",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 182651,
            "range": "± 681",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 16225,
            "range": "± 91",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 176061,
            "range": "± 985",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1928950,
            "range": "± 10515",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 135738,
            "range": "± 576",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 101648,
            "range": "± 334",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 632450,
            "range": "± 3020",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 244244,
            "range": "± 585",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 252713,
            "range": "± 682",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 77991,
            "range": "± 119514",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 128109,
            "range": "± 1500",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 559106,
            "range": "± 23916",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 338764,
            "range": "± 980",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 419,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 94,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 72,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 24,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 67,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 305457,
            "range": "± 1374",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 209186,
            "range": "± 995",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 668,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 5982,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 482,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "86d283146b7cfcf6b06d27b708fb096114b7f039",
          "message": "fix(shell): keep the cursor where Zsh left it after a resize redraw (#214)\n\nThe automatic popup records the cursor column in line-pre-redraw, before\nZsh draws the key just typed. The resize redraw sent that column with\nthe frame, and the frame ended by moving the cursor there, one column\noff from where Zsh had left it. Zsh then drew the next key over the last\none: after typing `ls proj/sub/` and resizing, typing `a` showed\n`ls proj/suba`.\n\nDaemon frames are now drawn between a cursor save and restore, and the\ncursor moves up by any rows the frame scrolls. The resize redraw clamps\nits recorded row to a shorter terminal's last row first, as the renderer\ndoes, so that the clamp is not mistaken for scrolled rows. For the automatic render\nand the cache-first path, which query the cursor just before drawing,\nthis ends where the frame's final move did. If that query gets no reply,\nthe cursor now stays put instead of moving to the fallback position.\n\nThose two paths also had branches that reused the recorded position\ninstead of querying it. They never ran: the popup snapshot they required\nis reset before either is reached. Remove them, the cached cursor row\nthat nothing else read, and in TRAPWINCH an unused local and a\nredundant visibility assignment.\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T20:31:19+09:00",
          "tree_id": "81b58ae389e20fd4ca7488ac296a54ca53bf4b0b",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/86d283146b7cfcf6b06d27b708fb096114b7f039"
        },
        "date": 1795866009489,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7166,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 67955,
            "range": "± 1022",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 790593,
            "range": "± 8100",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 201663,
            "range": "± 10306",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 90926,
            "range": "± 453",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 68322,
            "range": "± 618",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 26383,
            "range": "± 86",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 25903,
            "range": "± 384",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 30884,
            "range": "± 677",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 188761,
            "range": "± 7699",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 190669,
            "range": "± 1304",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 194639,
            "range": "± 738",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 198122,
            "range": "± 2211",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 18068,
            "range": "± 129",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 190917,
            "range": "± 8344",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2026084,
            "range": "± 16244",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 162148,
            "range": "± 2743",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 126423,
            "range": "± 1973",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 662313,
            "range": "± 13644",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 247270,
            "range": "± 8235",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 272140,
            "range": "± 954",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 62338,
            "range": "± 234971",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 115698,
            "range": "± 4232",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 556627,
            "range": "± 14750",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 401941,
            "range": "± 2649",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 588,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 78,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 65,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 61,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 45,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 278832,
            "range": "± 9527",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 191377,
            "range": "± 821",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 106,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 738,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6606,
            "range": "± 48",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 643,
            "range": "± 11",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "222cbf6381ca8846cf942998f7264cc4ffee27f9",
          "message": "fix(daemon): clear a previous popup where the scroll moved it (#216)\n\n* fix(daemon): clear a previous popup where the scroll moved it\n\nWhen a session frame scrolls to make room for the popup, the daemon\nerased the previous popup before scrolling, but decided which of its rows\nthe new popup covers with the new popup's post-scroll rows. A previous\npopup row inside the new popup before the scroll but above it afterwards\nonly lost the cells left of the popup, and the scroll carried the rest of\nit above the new popup.\n\nWrite the scroll first and clear the previous popup at its post-scroll\nrows, dropping rows the scroll pushed off the screen.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* refactor(daemon): shift the previous popup by the scroll inside send_frame\n\nCallers pass the scroll and the previous popup in the rows they know, and\nsend_frame places the stale-row clear after the scroll. A resize no\nlonger needs its own full clear when the popup moves or changes width:\nthe new popup's rows erase whole lines, and the stale-row clear erases\nthe rest.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* refactor(ui): leave rows the new popup covers to the popup\n\nThe new popup erases each row it draws whole, so erasing the cells left of\nit beforehand only repeated that.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T22:02:38+09:00",
          "tree_id": "ed36380897e3f21cb71ff30bb238bb76240bb409",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/222cbf6381ca8846cf942998f7264cc4ffee27f9"
        },
        "date": 1795871510725,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 8656,
            "range": "± 77",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 84133,
            "range": "± 570",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1028045,
            "range": "± 23826",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 255547,
            "range": "± 2188",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 116416,
            "range": "± 2490",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 84771,
            "range": "± 704",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 33403,
            "range": "± 174",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 33635,
            "range": "± 227",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 39630,
            "range": "± 422",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 249653,
            "range": "± 1175",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 250332,
            "range": "± 1872",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 254968,
            "range": "± 2871",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 263521,
            "range": "± 956",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23555,
            "range": "± 151",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 250672,
            "range": "± 1268",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2625137,
            "range": "± 8551",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 205756,
            "range": "± 1243",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 156911,
            "range": "± 1611",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 826916,
            "range": "± 6132",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 322363,
            "range": "± 4773",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 316900,
            "range": "± 8367",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 79153,
            "range": "± 300356",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 146100,
            "range": "± 7124",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 732675,
            "range": "± 5812",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 524558,
            "range": "± 5311",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 621,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 93,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 84,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 79,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 56,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 53,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 368554,
            "range": "± 3299",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 253215,
            "range": "± 1988",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 861,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7701,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 789,
            "range": "± 7",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a6d537851a205709ea11041d9e041f1f53dae6fa",
          "message": "fix(shell): give command names their kind after a separator (#217)\n\n* fix(shell): give command names their kind after a separator\n\nCapture decided command position with _zacrs_is_cmd_pos, which misses an\nempty word after a separator: after `ls | `, command names got no kind\nand sorted together with parameters and reserved words. Names now take\ntheir kind where compsys completes command names (the -command- context,\nwhich _main_complete and the _normal entry both set) and the line is in\ncommand position as the engine is told (_zacrs_command_context).\nPrecommands such as sudo, command or nohup also reach -command-, but run\nexternal programs, so names after them keep no kind, as before.\n\nGiving each name its kind called a function per name: about 100 ms for\nthe 3,700 names after a pipe. Calls with 32 names or more now split\nnames into aliases, functions, builtins and commands with one set\noperation per kind, against name lists built on first use; fewer names\nare still looked up one by one. Kinds are ranked before source order,\nso splitting by kind does not change the popup. Calls with a group\ndescription (-X, added by the format style) take the one-expansion\nroutes too, for command names and plain argument matches alike.\n\nCapture time, 15 inputs per round, alternating with main:\n- `ls | ` (about 3,700 names): median 12.2-15.8 ms on main,\n  18-23 ms here, for kinds main did not assign.\n- `ls | ` with a descriptions format style: 37.4-37.8 ms on main,\n  20.6-22.7 ms here.\n- `g` (about 220 names): median 13.6-16.8 ms on main, 10.6-12.7 ms here.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test(shell): cover command-name kinds after a real sudo\n\nThe fake sudo case was removed with the word-index check, so no\nregression covered real sudo completion, which reaches names through\n_command_names -e. Run it against a PATH with one external command that\nis also a function, and check that the captured name gets no kind.\nWithout the command-position check of the line, it gets `function`.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test(shell): check every kind captured after sudo, on the bulk route\n\nReview of the sudo regression: it filtered the capture down to the test\ncommand, so a wrong kind on the environment variable names sudo also\noffers would pass, and its single command only took the per-name route.\nOffer 33 commands so the call takes the bulk route, record every kind\ncaptured, and say that names after sudo take no kind at all.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T22:18:01+09:00",
          "tree_id": "7cbdfda63ee2e9afb775c44dc31a9e019b1d74ca",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/a6d537851a205709ea11041d9e041f1f53dae6fa"
        },
        "date": 1795872417021,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 5758,
            "range": "± 68",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 63897,
            "range": "± 298",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 803163,
            "range": "± 2399",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 210851,
            "range": "± 1370",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 93575,
            "range": "± 414",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 63937,
            "range": "± 296",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 22527,
            "range": "± 93",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 22970,
            "range": "± 104",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 26144,
            "range": "± 129",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 176272,
            "range": "± 858",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 175831,
            "range": "± 1243",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 177689,
            "range": "± 766",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 182262,
            "range": "± 918",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 16298,
            "range": "± 96",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 177260,
            "range": "± 1107",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1925921,
            "range": "± 17385",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 134664,
            "range": "± 1212",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 101107,
            "range": "± 300",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 640344,
            "range": "± 3947",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 250111,
            "range": "± 914",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 253261,
            "range": "± 1227",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 78251,
            "range": "± 13184",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 130366,
            "range": "± 25109",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 564289,
            "range": "± 10896",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 339806,
            "range": "± 2933",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 414,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 94,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 73,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 24,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 67,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 303237,
            "range": "± 1040",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 209132,
            "range": "± 805",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 666,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 5984,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 481,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "026398f7a8e3f163d383ec7530fe197a6b5a1793",
          "message": "fix(client): ask where the cursor is after a resize in a popup session (#220)\n\n* fix(client): ask where the cursor is after a resize in a popup session\n\nOn resize, the session client reported the cursor row it had before, so\non a terminal that moves its content (scrollback pulled in when it grows,\nlines pushed out when it shrinks) the daemon drew the popup at the old\nrow and cleared the rows the old popup had left, which now show other\nlines.\n\nThe client now asks the terminal for the cursor position (DSR) after\nSIGWINCH. Keys that arrive before the reply are handled after the\nredraw, and a reply that misses the 500 ms wait is discarded when it\narrives. Without a reply, the client keeps the old position, clamped to\nthe new size. The daemon moves the previous popup by as many rows as the\ncursor moved before clearing what the new popup does not cover, and the\nclient does the same for the popup it clears when the session ends.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* refactor(client): settle resize bursts before redrawing a popup session\n\nCoalesce SIGWINCHes that arrive while a resize waits for the cursor\nposition into one redraw for the size the terminal settles on, and do\nnot wait for another reply while an earlier one is still due. Replay\nkeys typed before the session through the same queue as keys typed\nduring a resize. rows_moved now also drops rows moved past the bottom,\nso the client and the daemon clip the moved popup the same way.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* fix(client): keep late cursor replies out of the shell\n\nA cursor reply that misses the wait no longer outlives the session:\nbefore handing unread keys back to the shell, the client waits up to\nthe same timeout for replies still due and drops them. A burst of\nresizes keeps the last reported position when a later query gets no\nreply, and a query that cannot be written falls back like a timeout\ninstead of ending the session with the popup on screen.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* fix(client): clear the popup before waiting for late cursor replies\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T22:35:00+09:00",
          "tree_id": "df2e414481988e6b601d2573405a492015b6b3be",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/026398f7a8e3f163d383ec7530fe197a6b5a1793"
        },
        "date": 1795873459108,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 8709,
            "range": "± 372",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 84541,
            "range": "± 961",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1035018,
            "range": "± 36651",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 255184,
            "range": "± 1713",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 115797,
            "range": "± 723",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 84664,
            "range": "± 622",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 33858,
            "range": "± 120",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 33966,
            "range": "± 2577",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 39730,
            "range": "± 374",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 249889,
            "range": "± 4453",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 252438,
            "range": "± 8534",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 254985,
            "range": "± 1210",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 265304,
            "range": "± 2362",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23696,
            "range": "± 212",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 250527,
            "range": "± 1429",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2643665,
            "range": "± 43603",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 206954,
            "range": "± 8273",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 158406,
            "range": "± 1749",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 831933,
            "range": "± 4429",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 331936,
            "range": "± 2217",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 316576,
            "range": "± 1396",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 79565,
            "range": "± 364975",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 148402,
            "range": "± 5809",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 740151,
            "range": "± 9035",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 528051,
            "range": "± 5184",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 636,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 93,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 84,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 79,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 57,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 53,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 369881,
            "range": "± 1667",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 255776,
            "range": "± 1886",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 135,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 858,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7706,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 802,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5c4a8755c8c7ebd8e865245806117bd23c797716",
          "message": "Merge pull request #219 from oyoshot/refactor/completion-providers\n\nfeat(completion): gather filesystem candidates in Rust, with the adapter contract and latency work",
          "timestamp": "2026-11-29T02:17:13+09:00",
          "tree_id": "2a122c1decf9d49e822d1efe70f029c6706a79cf",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/5c4a8755c8c7ebd8e865245806117bd23c797716"
        },
        "date": 1795886779659,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 6921,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 65469,
            "range": "± 823",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 774484,
            "range": "± 31858",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 207901,
            "range": "± 1127",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 90103,
            "range": "± 1025",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 66644,
            "range": "± 418",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 23818,
            "range": "± 590",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 23834,
            "range": "± 186",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 28832,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 184735,
            "range": "± 4704",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 185860,
            "range": "± 1594",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 189908,
            "range": "± 1245",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 193040,
            "range": "± 2093",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 17681,
            "range": "± 459",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 185866,
            "range": "± 3745",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1977625,
            "range": "± 90823",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 151049,
            "range": "± 1043",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 116621,
            "range": "± 2025",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 645656,
            "range": "± 5089",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 227675,
            "range": "± 749",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 267300,
            "range": "± 822",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 61518,
            "range": "± 258298",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 115143,
            "range": "± 3854",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 552518,
            "range": "± 11119",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 387142,
            "range": "± 6990",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 589,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 78,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 24,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 283519,
            "range": "± 4259",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 192612,
            "range": "± 1014",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 106,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 740,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 6995,
            "range": "± 55",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 650,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "48de96be1e68fda39f41fa29d779bb1056ec3347",
          "message": "fix(shell): declare the globals the adapter creates on the first key (#223)\n\n* fix(shell): declare the globals the adapter creates on the first key\n\nWith WARN_CREATE_GLOBAL set, the first keys printed a warning on the edit\nline for each parameter a function created without declaring it: REPLY,\n_zacrs_captured, the two self-insert bookkeeping flags, and the match\nvariables left behind by the cursor position reply. The match variables\nare now local to that function, so they no longer overwrite the user's.\n\nThe older-binary regression now also checks that the binary was asked,\nso it cannot pass for an adapter that never makes the request. Two rows\nof the contract's differences table said less than the code does.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* fix(shell): stop the blank-line check overwriting the user's MATCH\n\nThe check for a blank line ran a regex on every changed key, which set\nMATCH, MBEGIN and MEND in the user's shell. It is a glob now, here and\nin the gather helper.\n\nThe two assignments at the top of the entry file warned when a plugin\nmanager sourced it from inside a function. They are declared now, and\nthe regression loads the plugin that way. It also waits for the popup at\ncommand position before its last check, which used to run while that\nredraw was still in progress, and it reports a warning from any\nfunction. _zacrs_captured is declared beside the code that fills it and\n_zacrs_insert_shared beside its neighbour.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Fable 5.2 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T10:58:18+09:00",
          "tree_id": "a078ad4431471d0ac6f72818345e701e50b55bf6",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/48de96be1e68fda39f41fa29d779bb1056ec3347"
        },
        "date": 1795918038815,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 5093,
            "range": "± 77",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 56613,
            "range": "± 1828",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 734974,
            "range": "± 58270",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 207557,
            "range": "± 9513",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 84470,
            "range": "± 375",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 56669,
            "range": "± 2637",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 18770,
            "range": "± 1118",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 20247,
            "range": "± 2656",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21907,
            "range": "± 779",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 155824,
            "range": "± 8416",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 152255,
            "range": "± 12202",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 153432,
            "range": "± 1598",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 157215,
            "range": "± 8073",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 14185,
            "range": "± 117",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 150354,
            "range": "± 951",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1677368,
            "range": "± 40129",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 117578,
            "range": "± 7248",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 89748,
            "range": "± 4833",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 579041,
            "range": "± 63336",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 221035,
            "range": "± 2663",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 228852,
            "range": "± 7823",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 71219,
            "range": "± 141710",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 117774,
            "range": "± 35237",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 512188,
            "range": "± 20969",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 301575,
            "range": "± 2357",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 389,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 21,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 87,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 19,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 67,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 62,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 20,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 27,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 289106,
            "range": "± 14069",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 201155,
            "range": "± 6412",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 89,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 616,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 5624,
            "range": "± 305",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 450,
            "range": "± 16",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "802204fd3d24d9d4b6093ac4706086a87396025c",
          "message": "test(shell): cancel the recursive edit with a key, not an interrupt (#224)\n\nhook_recursion.zsh timed out on macOS in 5 of the last 103 CI runs. Zsh\ncan leave a terminal interrupt pending until more input arrives. The\ntest released it with a second interrupt, but both failures since that\nwas added show the second one also aborting the function that called\nrecursive-edit: the buffer is not restored and \"returned\" is never\nprinted. None of 40 passing macOS logs took that path.\n\nThe cancel case now sends a key bound to the builtin send-break widget.\nIt expects the same markers, and no signal is involved, so there is\nnothing left to be pending.\n\nCo-authored-by: Claude Fable 5.2 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T11:12:54+09:00",
          "tree_id": "cdbdbd908e2a62c15cd9dd85d02f00ec26c5e027",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/802204fd3d24d9d4b6093ac4706086a87396025c"
        },
        "date": 1795918930027,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 8269,
            "range": "± 136",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 80844,
            "range": "± 2070",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 999481,
            "range": "± 19380",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 260861,
            "range": "± 8337",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 112928,
            "range": "± 757",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 81919,
            "range": "± 604",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 29952,
            "range": "± 141",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 30433,
            "range": "± 235",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 35624,
            "range": "± 335",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 247508,
            "range": "± 1846",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 250233,
            "range": "± 1225",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 254275,
            "range": "± 1119",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 263211,
            "range": "± 1815",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23106,
            "range": "± 433",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 246836,
            "range": "± 1193",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2589763,
            "range": "± 68210",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 198497,
            "range": "± 19780",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 149496,
            "range": "± 2131",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 788824,
            "range": "± 12350",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 280799,
            "range": "± 7663",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 311662,
            "range": "± 2587",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 76490,
            "range": "± 361263",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 143503,
            "range": "± 52964",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 712489,
            "range": "± 10127",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 507836,
            "range": "± 4220",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 639,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 93,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 84,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 79,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 59,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 56,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 369274,
            "range": "± 4786",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 257556,
            "range": "± 638",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 134,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 855,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7586,
            "range": "± 58",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 726,
            "range": "± 15",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "21f5fe5d02a2deaa8c2a00eb439bce021ae3b5ca",
          "message": "fix(shell): leave the popup to the next key after a resize (#222)\n\n* fix(shell): leave the popup to the next redraw after a resize\n\nBefore TRAPWINCH runs, Zsh redraws the line and erases everything from\nits prompt to the bottom of the screen, the popup with it, wherever the\nterminal moved it. The trap then cleared the popup's old rows and drew it\nagain below the cursor row it had recorded. On a terminal that moves its\ncontent on resize, those rows show other lines by then: the trap erased\nthem and drew over them, and the next redraw erased them again.\n\nThe trap now only forgets the popup. The next redraw asks the terminal\nwhere the cursor is and draws the popup there. The trap no longer talks\nto the daemon or writes to the terminal.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* refactor(shell): drop what only the resize redraw used\n\n- TRAPWINCH returns when the size did not change: Zsh then redraws\n  nothing and the popup is still where it was recorded. It no longer\n  resets the type-ahead state, and clears the previous buffer so the\n  next key draws the popup again even if it does not edit the line.\n- Remove _zacrs_ignore_next_winch, which was only ever set while a popup\n  session made the trap return anyway.\n- The daemon no longer serves a render request from the active popup by\n  popup_key; only the resize redraw sent one.\n- Share the popup's row clears between drawing and clearing.\n- Tests: share settle(), rename the resize test after what it checks,\n  and cover a SIGWINCH without a resize.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* fix(shell): compare a SIGWINCH with the size the popup was drawn for\n\nAn edit resets the Tab reuse snapshot before the next frame replaces the\npopup, so a same-size SIGWINCH in between made the trap forget a popup\nstill on screen. Record the size with the popup's rows instead. The PTY\ndriver can now send SIGWINCH just before a cursor position reply.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T11:27:17+09:00",
          "tree_id": "b1af0ef23b04385ba7340741d3f3f83ba848dd5e",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/21f5fe5d02a2deaa8c2a00eb439bce021ae3b5ca"
        },
        "date": 1795919799408,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 7558,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 84437,
            "range": "± 503",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1292601,
            "range": "± 72795",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 278581,
            "range": "± 7321",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 125953,
            "range": "± 3938",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 84244,
            "range": "± 1068",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 28945,
            "range": "± 186",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 30763,
            "range": "± 1047",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 33562,
            "range": "± 722",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 234568,
            "range": "± 1578",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 234931,
            "range": "± 2571",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 238286,
            "range": "± 944",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 243382,
            "range": "± 1056",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 21750,
            "range": "± 153",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 235554,
            "range": "± 683",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2594427,
            "range": "± 17745",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 177258,
            "range": "± 1571",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 134233,
            "range": "± 789",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 853202,
            "range": "± 22165",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 310412,
            "range": "± 5169",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 321593,
            "range": "± 1799",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 100675,
            "range": "± 156158",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 174218,
            "range": "± 8993",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 934304,
            "range": "± 21062",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 459399,
            "range": "± 3597",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 571,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 103,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 78,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 74,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 53,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 405885,
            "range": "± 2025",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 280838,
            "range": "± 4036",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 118,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 821,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 7455,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 714,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b0e534a2e54ca2f6e5bac037a88a160182353df7",
          "message": "fix(ui): keep truncated candidates within their width (#225)\n\n* fix(ui): keep truncated candidates within their width\n\n`truncate_to_width` counted columns character by character, but the\nlayout measures the whole string, and a string can be wider than its\ncharacters: an emoji presentation sequence such as `❤` with U+FE0F takes\ntwo columns, while each character counts one or none. A description of\nsuch hearts came back wider than the columns left for it, the gap before\nit underflowed, and the panic took down the daemon, which renders on its\nmain thread. A 30-column terminal was enough.\n\nAfter cutting, the result is now measured as a string and shortened one\ncharacter at a time, each with the zero-width characters after it, until\nit fits. A joiner left before the ellipsis is dropped, so a cut inside an\nemoji ZWJ sequence does not join the ellipsis to the last emoji. Control\ncharacters count as one column, as the string width counts them.\n\nText that fits takes the same path as before; the shortening is kept out\nof line so that this path stays as fast. In `text_processing_bench`,\ntruncating text that does not fit takes about 2-10 ns longer.\n\nProperty tests check that truncation stays within the width and that a\ncandidate row fills it exactly. The popup row test now also covers emoji\ndescriptions at several widths.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test(fuzzy): check the numeric order on every short string\n\n`sort_by` may panic when its comparison is not a total order, and the\nnumeric text order was only checked for antisymmetry on eleven strings.\nCheck every string of up to four characters drawn from characters\nbefore, among and after the digits, including multibyte ones: sorted,\neach is below every later one from either side.\n\nA Kani proof of this order ran out of memory even for strings of two\nbytes, so the proof harness section now names string loops inside\nanother loop as too large to check.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T11:38:19+09:00",
          "tree_id": "a54ff837289b34b93b030be129c0279a81f6bbd5",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/b0e534a2e54ca2f6e5bac037a88a160182353df7"
        },
        "date": 1795920442678,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 5415,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 60648,
            "range": "± 241",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 789022,
            "range": "± 5674",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 203569,
            "range": "± 6318",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 91833,
            "range": "± 331",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 61879,
            "range": "± 286",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20615,
            "range": "± 1026",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 20292,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 24127,
            "range": "± 105",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 164325,
            "range": "± 807",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 165280,
            "range": "± 908",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 167398,
            "range": "± 1250",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 170457,
            "range": "± 962",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 15235,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 164614,
            "range": "± 1025",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1816516,
            "range": "± 13645",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 127841,
            "range": "± 753",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 95521,
            "range": "± 4759",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 609978,
            "range": "± 6504",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 242439,
            "range": "± 1789",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 248123,
            "range": "± 1526",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 76920,
            "range": "± 156226",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 126397,
            "range": "± 1494",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 552851,
            "range": "± 5370",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 327112,
            "range": "± 2647",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 425,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 108,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 81,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 24,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 81,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 305937,
            "range": "± 5395",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 210758,
            "range": "± 1508",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 669,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 5967,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 482,
            "range": "± 2",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b7e58ec40541078c92f5b7e6dee6a8597a70952d",
          "message": "refactor(app): make the candidate list and filter text private (#226)\n\nApp caches filtered indices into all_candidates per filter text. With\nboth fields public, outside code could change them behind the cache's\nback: type_char then reused stale indices and missed matches, or\nindexed past a truncated candidate list and panicked.\n\nBoth fields are now private, with read-only accessors. The candidate\nlist never changes after construction, and only type_char and backspace\nchange the filter text. update_filter is gone; backspace calls\nupdate_filter_with_scope directly.\n\nTwo tests wrote the fields directly. The render test now types the\nfilter, and the popup test builds its candidate with the oversized\ndescription up front, with a short text so that only the description\ncan push the width past u16::MAX.\n\nCloses #11\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T11:49:54+09:00",
          "tree_id": "1ffbf628a8ee161cee8e1bdb39ab9b25e2fe57ba",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/b7e58ec40541078c92f5b7e6dee6a8597a70952d"
        },
        "date": 1795921133605,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 4829,
            "range": "± 272",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 56445,
            "range": "± 804",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 659453,
            "range": "± 5017",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 194363,
            "range": "± 1176",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 85773,
            "range": "± 932",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 57174,
            "range": "± 615",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 18289,
            "range": "± 115",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 17299,
            "range": "± 221",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 21537,
            "range": "± 472",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 167658,
            "range": "± 1466",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 164001,
            "range": "± 6346",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 169642,
            "range": "± 5163",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 172635,
            "range": "± 2006",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 15327,
            "range": "± 148",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 168524,
            "range": "± 1622",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1728328,
            "range": "± 15560",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 115770,
            "range": "± 875",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 89081,
            "range": "± 1626",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 540307,
            "range": "± 4443",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 172594,
            "range": "± 4126",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 220978,
            "range": "± 2015",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 64599,
            "range": "± 294897",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 109438,
            "range": "± 98729",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 501949,
            "range": "± 6825",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 297791,
            "range": "± 9221",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 482,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 67,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 64,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 18,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 59,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 29,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 277800,
            "range": "± 2237",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 173303,
            "range": "± 1368",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 79,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 566,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 5048,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 525,
            "range": "± 9",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3779a8f6a08b3d8b94da1af8d3e8e9b98fc3bc78",
          "message": "Merge pull request #221 from oyoshot/worktree-config-max-visible\n\nfeat(config): set the popup's row limit with [popup] max_rows",
          "timestamp": "2026-11-29T12:08:29+09:00",
          "tree_id": "9c4492aed306668672cb1f98f7b84a8d7bb05a52",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/3779a8f6a08b3d8b94da1af8d3e8e9b98fc3bc78"
        },
        "date": 1795922228680,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 4636,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 54084,
            "range": "± 557",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 632751,
            "range": "± 8827",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 185753,
            "range": "± 5207",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 79269,
            "range": "± 1161",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 52529,
            "range": "± 930",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 16860,
            "range": "± 253",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 15758,
            "range": "± 463",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 20237,
            "range": "± 425",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 160041,
            "range": "± 1384",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 159005,
            "range": "± 6592",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 164374,
            "range": "± 1129",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 163980,
            "range": "± 6176",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 14861,
            "range": "± 171",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 153465,
            "range": "± 12087",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1623853,
            "range": "± 32529",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 106356,
            "range": "± 372",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 81926,
            "range": "± 903",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 505277,
            "range": "± 11909",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 161285,
            "range": "± 3582",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 208018,
            "range": "± 9914",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 61305,
            "range": "± 310174",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 101672,
            "range": "± 133775",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 459021,
            "range": "± 8809",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 276513,
            "range": "± 4727",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 429,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 60,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 58,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 55,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 20,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 25,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 29,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 31,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 254828,
            "range": "± 1441",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 158417,
            "range": "± 605",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 71,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 513,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 4842,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 487,
            "range": "± 8",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d7e34da8af635fe1adef8069e478e5a1f1b82bd7",
          "message": "fix(shell): keep helper results out of the user's REPLY (#227)\n\n* fix(shell): keep helper results out of the user's REPLY\n\nHelpers return through REPLY and zsocket writes it, so every key\noverwrote the user's global: a value left by read was gone after the\nnext key. Each function that reads such a result now declares its own\nREPLY, and the load-time declaration added in #223 goes away with the\nwarning it worked around, also when a plugin manager sources the file\nfrom a function that has its own local REPLY.\n\nThe regression makes the user's REPLY read-only, so a write that is not\nto a function's local is an error on the edit line.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* fix(shell): let the daemon's handshake reach the function that reads it\n\n_zacrs_ensure_daemon returns the handshake through REPLY, so with a\nREPLY of its own the caller read nothing: a daemon started for a CLI\nwithout `daemon ensure` lost the capabilities it had just reported.\nFound in review of the previous commit.\n\nThe regression for the user's REPLY now reads the value back after each\nstep rather than relying on a read-only error, which zsocket's\nredirected stderr hides, and it drives Space and Enter expansion, a\nresize and a reload as well. Each declaration at an entry point makes it\nfail when removed.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* test(shell): find a running daemon in the older-CLI regression\n\nThe test let the adapter start the daemon and so depended on the\n200 ms the adapter waits for its socket: under load 3 of 16 runs\nfailed. The fake CLI now has a daemon running before it rejects\n`daemon ensure`, and the adapter finds it with a ping. The handshake\nstill has to travel the same way, and the test still fails with the\ndefect put back.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Fable 5.2 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T19:00:27+09:00",
          "tree_id": "16e25285ebe4af374924829f74a60c7b6fa0c03c",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/d7e34da8af635fe1adef8069e478e5a1f1b82bd7"
        },
        "date": 1795946980863,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 8342,
            "range": "± 76",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 79780,
            "range": "± 298",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 1002426,
            "range": "± 23358",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 258659,
            "range": "± 4372",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 111633,
            "range": "± 7500",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 80384,
            "range": "± 1215",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 29604,
            "range": "± 285",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 29686,
            "range": "± 933",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 35509,
            "range": "± 389",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 247366,
            "range": "± 29763",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 246645,
            "range": "± 1631",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 249091,
            "range": "± 2749",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 260441,
            "range": "± 15221",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 23080,
            "range": "± 1003",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 244545,
            "range": "± 2567",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 2589272,
            "range": "± 35904",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 190065,
            "range": "± 2322",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 144840,
            "range": "± 1835",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 793450,
            "range": "± 19246",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 282142,
            "range": "± 10183",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 309627,
            "range": "± 4606",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 77952,
            "range": "± 380055",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 143610,
            "range": "± 1527",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 714161,
            "range": "± 7547",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 503146,
            "range": "± 4339",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 629,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 122,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 107,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 103,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 62,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 62,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 371149,
            "range": "± 2304",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 256503,
            "range": "± 2819",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 133,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 861,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 8244,
            "range": "± 66",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 811,
            "range": "± 21",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "105966658+oyoshot@users.noreply.github.com",
            "name": "oyoshot",
            "username": "oyoshot"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bb3b45fedda2b72309112fb79d33f939e6910e83",
          "message": "perf(shell): ask for the cursor position once on a key that gathers (#228)\n\n* perf(shell): ask for the cursor position once on a key that gathers\n\nWith a daemon and a cache key, a changed key first probes the daemon's\ncache and, on a miss, gathers and sends the result. Each of the two\nrequests asked the terminal where the cursor is. The second answer is the\nfirst one unless the terminal was resized in between, so the render after\nthe gather now reuses it and asks again only when LINES or COLUMNS moved.\nKeys typed during the gather are still caught by the PENDING check before\nthe render.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n* test(shell): wait for the redraw hook before counting cursor queries\n\nThe probe key could arrive as type-ahead, which defers the hook until\nafter the probe, so a query for the earlier buffer was sometimes counted\nagainst the key under test. A hook registered after the plugin's now\nreports the buffer the plugin has finished with, and no key is sent to\nfind out. The comment on the resize guard said more than Zsh does: it\nsees a new size inside a widget only when the gather forks or blocks.\n\nCo-Authored-By: Claude Fable 5.2 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Fable 5.2 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T19:30:14+09:00",
          "tree_id": "3365f4eec051f7a36c8eeb9e0ced342fa4e11948",
          "url": "https://github.com/oyoshot/zsh-autocomplete-rs-proto/commit/bb3b45fedda2b72309112fb79d33f939e6910e83"
        },
        "date": 1795948769171,
        "tool": "cargo",
        "benches": [
          {
            "name": "filter_scaling/100",
            "value": 5470,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/1000",
            "value": 61679,
            "range": "± 377",
            "unit": "ns/iter"
          },
          {
            "name": "filter_scaling/10000",
            "value": 780434,
            "range": "± 3533",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/empty",
            "value": 207837,
            "range": "± 969",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/1char",
            "value": 91950,
            "range": "± 343",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/3char",
            "value": 61534,
            "range": "± 361",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/exact",
            "value": 20597,
            "range": "± 115",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/no_match",
            "value": 20272,
            "range": "± 87",
            "unit": "ns/iter"
          },
          {
            "name": "filter_query_variants/long",
            "value": 23865,
            "range": "± 148",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/3char",
            "value": 163459,
            "range": "± 1086",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/normalized_exact",
            "value": 163997,
            "range": "± 1033",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/long_normalized",
            "value": 166894,
            "range": "± 1038",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_query_variants/no_match",
            "value": 169869,
            "range": "± 780",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/100",
            "value": 15031,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/1000",
            "value": 164234,
            "range": "± 983",
            "unit": "ns/iter"
          },
          {
            "name": "filter_unicode_scaling/normalized_primary/10000",
            "value": 1813417,
            "range": "± 13730",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/full_rescan_git",
            "value": 128728,
            "range": "± 627",
            "unit": "ns/iter"
          },
          {
            "name": "filter_sequence/incremental_git",
            "value": 95006,
            "range": "± 709",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_prefix_cargo",
            "value": 604488,
            "range": "± 6327",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/normal_typo_calude",
            "value": 237751,
            "range": "± 1987",
            "unit": "ns/iter"
          },
          {
            "name": "command_typo_rescue/rescue_typo_calude",
            "value": 245962,
            "range": "± 1169",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/0",
            "value": 76455,
            "range": "± 164378",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/100",
            "value": 127372,
            "range": "± 1411",
            "unit": "ns/iter"
          },
          {
            "name": "abbreviation_injection_and_filter/1000",
            "value": 559369,
            "range": "± 4843",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/full_rescan_roundtrip_git",
            "value": 325047,
            "range": "± 1774",
            "unit": "ns/iter"
          },
          {
            "name": "app_backspace_sequence/app_cache_roundtrip_git",
            "value": 415,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_no_trunc",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/ascii_trunc",
            "value": 107,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_no_trunc",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/cjk_trunc",
            "value": 81,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_no_trunc",
            "value": 24,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "truncate_to_width/mixed_trunc",
            "value": 83,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/1field",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/2fields",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/3fields",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_line/long_desc",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/unique_1000",
            "value": 302639,
            "range": "± 1166",
            "unit": "ns/iter"
          },
          {
            "name": "parse_lines_dedup/duplicates_50pct_1000",
            "value": 209015,
            "range": "± 925",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/10",
            "value": 95,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/100",
            "value": 668,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/with_prefix/1000",
            "value": 5966,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "compute_common_prefix/no_prefix/1000",
            "value": 476,
            "range": "± 1",
            "unit": "ns/iter"
          }
        ]
      }
    ]
  }
}