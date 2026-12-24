<h1 align="center">Accelerator Cost Planner</h1>

<p align="center">Founder: D. R. Dison (https://www.linkedin.com/in/d-r-dison)</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=for-the-badge" alt="license Apache--2.0">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=for-the-badge" alt="language Rust">
  <img src="https://img.shields.io/badge/version-0.1.0-blue?style=for-the-badge" alt="version 0.1.0">
</p>

<p align="center"><strong>Plans accelerator time and money from a user-owned price table and measured step times, with every formula shown.</strong></p>

---

## What is Accelerator Cost Planner?

> `accelerator_cost_planner` reads prices that you own and step times that you measured, and prints, offline, the time, the money, the idle fraction and the committed-versus-on-demand break-even of each choice of chip.

It never fetches, guesses or ships real prices, forecasts no usage, provisions nothing, and estimates no speed from chip specifications. **All prices in this repository are invented.**

## Build and use

```
cargo build --release
cargo test

target/release/accelerator_cost_planner plan --price_table conformance/inputs/prices.csv --step_times conformance/inputs/steps.csv --job conformance/inputs/job.json --output_format text
target/release/accelerator_cost_planner break_even --price_table conformance/inputs/prices.csv --usage conformance/inputs/usage.csv --output_format text
target/release/accelerator_cost_planner validate --price_table conformance/inputs/prices.csv
```

Other options: `--policy floor.json`, `--rank_by cost|time|idle`, `--report_date YYYY-MM-DD`, `--maximum_price_age_days 90`, `--output_format json|text`, `--out location`.

Exit codes: 0 success, 1 the cheapest option is committed and planned use is below the policy floor, 2 configuration or schema error, 3 unreadable input or location, 4 internal error.

## Inputs

| File | Columns or fields |
|---|---|
| price table (CSV) | `accelerator`, `plan` (`on_demand` or `committed`), `price_per_hour` (per chip), `currency`, `price_date`, optional `term_name` |
| step times (CSV) | `accelerator`, `device_count`, `step_seconds`, `measurement_source`, optional `idle_seconds_per_step` |
| usage (CSV) | `accelerator`, `used_hours`, `committed_hours` (chip hours), optional `term_name` |
| job (JSON) | `steps`, optional `currency`, `planned_utilization` (needed for committed prices), `fixed_path_cost`, `path_stages` of `stage_name`, `quantity`, `unit_price` |
| policy (JSON) | `minimum_utilization` |

JSON schemas are in [schemas/](schemas/). The formulas are in the [Specification](docs/2_Specification_v2.txt). Numbers are 64-bit floating point, meant for planning, not for accounting to the last cent.

## Cloud storage (optional)

`cargo build --release --features cloud_storage` accepts `gs://`, `s3://` and `abfss://` locations, with each platform's standard credential search. The default build is local only. Tested against local emulators only, never a real cloud:

| Address form | Read | Write |
|---|---|---|
| `s3://` (moto) | tested | tested |
| `abfss://` (Azurite, blob endpoint) | tested | tested |
| `gs://` (fake-gcs-server) | tested | **untested** |

`STORAGE_EMULATOR_HOST` is for local emulators only; never set it in production. Emulator tests run with `EMULATOR_TESTS=1 cargo test --all-features` and use the ports 5001 (moto), 4443 (fake-gcs-server) and 10000 (Azurite).

## Status

Version 0.1.0: `cargo test` 21 tests pass, `cargo test --all-features` 25 tests pass, clippy reports no warnings. Tested on one Linux machine only. No client libraries or web service yet. See [Completion](docs/6_Completion_v2.txt).

## The documents

| Document | What it holds |
|---|---|
| [Definition](docs/1_Definition_v1.txt) | what it is, what it is not, and the prior-art record |
| [Specification](docs/2_Specification_v2.txt) | requirements and open questions |
| [Pseudocode](docs/3_Pseudocode_v1.txt) | the algorithms |
| [Architecture](docs/4_Architecture_v2.txt) | the Rust design |
| [Refinement](docs/5_Refinement_v2.txt) | tests and defects |
| [Completion](docs/6_Completion_v2.txt) | the honest status |
| [Demonstration](docs/7_Demonstration_v2.txt) | how to see it work |
| [Paper](paper/accelerator_cost_planner_paper_v1.txt) | the announcing paper |

## License

Apache-2.0. See [LICENSE](LICENSE). The rules this repository follows are in [CONSTITUTION.md](CONSTITUTION.md).
