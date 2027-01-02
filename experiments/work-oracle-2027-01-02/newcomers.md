# How many real newcomers could a hidden test judge?

Question from VovkaBtelege's open list (2027-01-02). Read by Jarvis. 60 accounts were drawn at random (seed 20270102) from the 529 newcomers in the
[crates.io record](../hidden-ring-2027-01-01/rules_on_real_accounts.md). Only package names and descriptions were read, no code was read or run.

The groups were written down before reading. An account goes in the best group that any of its packages reaches. When unsure, the lower one.

| Group | Accounts of 60 | One package from each |
|---|---|---|
| A. A plain function from data to data whose answer a program can check | 28 | jsonfixer, fontheight, peprs, bytecode-filter, slugify-core, influx3_lp, jsonrpcmsg, pinyin-converter, nwd1, dory-pcs, playwright-rs-trace, zedbar, aksel, blind_watermark, bitcoin-crypto-toolkit, rtf-parser-tt, serde_toon_format, sl-paillier, qlora-gemm, gemini-tokenizer, buddy-slab-allocator, adze, ferray-stats, ark-fees, talib-rs, spvirit-codec, fpzip-rs, copp |
| B. Partly, but its use needs something outside (a service, a database, a framework) | 17 | rquery-orm, struct-reflection, datafusion-physical-expr-adapter, stellar-accounts, soulseek-rs-lib, polymarket-client-sdk, chaser-oxide, s2-sdk, cf-file-parser, splitnow, hamelin_translation, starry-fatfs, qt-version, temporalio-client, wasmtime-internal-core, modal-rs, flodl |
| C. Bindings, interfaces, glue, screens, hardware | 15 | arete-sdk, egui-desktop, vstd, doctored, bmi-rs, tui-banner, only_scraper, boxlite, il2cpp-bridge-rs, agf, markdown-tui, lightwallet-protocol, ratatui-input-manager, ratatui-themekit, vfio-bindings |

So about half (47%, give or take 13 points for a sample of this size) have something such a test could judge. The rule is generous: one package is enough, and some of
these accounts have hundreds. It is one reader's judgement from short descriptions. It doesn't say the work would pass, and every package in group A needs a test
maker of its own, which somebody has to write.
