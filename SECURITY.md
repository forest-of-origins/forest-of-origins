# 資安政策 / Security Policy

## 支援版本 / Supported Versions

| 版本 / Version | 安全更新支援 / Supported |
| :--- | :---: |
| `0.1.x` | ✅ |

---

## 安全設計保證 / Security Design Guarantees

- **記憶體安全與零未定義行為**：整個 Rust Workspace 強制套用 `unsafe_code = "forbid"`，並於 CI 執行 `cargo clippy --workspace --all-targets -- -D warnings`。
- **嚴格反序列化邊界**：`foo-core` 領域型別啟用 `#[serde(deny_unknown_fields)]` 與 `NonEmpty<T>` 邊界驗證；所有 TOML / JSON 輸入（包含瀏覽器端 Wasm 沙盒草案）皆經過強型別與 8 條 DAG 不變量檢查。
- **唯讀執行模型**：
  - `foo-db` 於生產環境僅以唯讀模式開啟單檔 SQLite 索引（`DELETE` journal 模式，無 `-wal` / `-shm` 附檔）。
  - `foo-rdf` 僅開放唯讀 SPARQL 1.1 查詢（`SparqlEvaluator`），不允許資料寫入或更新指令。
  - 官方 Docker 映像以非 root 使用者（`10001:10001`）運作，並支援 `--read-only` 唯讀根檔案系統掛載。
- **供應鏈完整性**：GitHub Release 的所有二進位檔與語料產物皆附帶確定性排序的 `SHA256SUMS.txt` 與四引擎 `SHA-256` 稽核報告（`foo-audit.json`），建置過程維持 **Zero-Python** 並鎖定 `Cargo.lock`（`--locked`）。

---

## 通報安全漏洞 / Reporting a Vulnerability

**請勿在公開 Issue 中揭露尚未修補的安全漏洞。**

**Please do not disclose unpatched security vulnerabilities in public issues.**

請透過 GitHub Security Advisories 私密通報：

- <https://github.com/forest-of-origins/forest-of-origins/security/advisories/new>

通報時建議附上：
1. 受影響的版本／Commit SHA 與元件（例如 `foo-server`、`foo-rdf`、`foo-wasm`、`Dockerfile`）。
2. 重現步驟或最小驗證範例（PoC）。
3. 預期影響範圍（例如阻斷服務、異常崩潰、資料完整性破壞等）。

我們會於收到通報後儘速確認並協調修補與公開時程。
