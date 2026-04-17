# film-toolkit MVP — PRD Completo

> **Status:** FINAL — todas as seções aprovadas. 26 tasks em 6 phases.
> **Executor:** Blind Claude Code agent, sequential execution via Ralph Loop.
> **Target repo:** `~/Projects/film-toolkit/` (peer do lucas-notes, MIT license)
> **Design doc base:** `docs/plans/2026-04-16-film-toolkit-design.md`
> **PRD final:** `docs/plans/2026-04-17-film-toolkit-prd.md`

---

## Meta

- **Executor:** agente Claude Code sem contexto prévio, sequencial
- **Execução:** uma task por vez, crash-safe via `progress.json`
- **State tracking:** `docs/progress.json` + scripts `next-task.py` / `verify-task.py` / `complete-task.py`
- **Cada task declara:** inputs, outputs, docs to update, verification steps
- **Agente lê:** este header + seção da task atual (não precisa ler o resto)
- **Design doc base:** `/Users/lfari/Projects/lucas-notes/docs/plans/2026-04-16-film-toolkit-design.md`

---

## Stack

### Linguagem e toolchain
- **Rust 2024 edition**
- **rust-toolchain.toml** pinado em stable (via `[toolchain] channel = "1.82.0"`, bump deliberado)
- **cargo-workspace** com 4 crates: `filmkit` (bin), `filmkit-core` (lib), `filmkit-ffmpeg` (lib), `filmkit-ai` (lib)

### Dependências principais (por crate)

**filmkit (binary):**
- `clap` 4.x com `derive` — CLI parsing, subcommands, help auto
- `anyhow` 1.x — error aggregation no binary
- `miette` 7.x — pretty error display com source spans
- `indicatif` 0.17.x — TTY progress bar
- `is-terminal` — TTY detection
- `tokio` 1.x features `["rt-multi-thread","fs","process","io-util"]`
- `serde_json` 1.x — NDJSON output events

**filmkit-core (lib):**
- `serde` 1.x + `serde_json` 1.x + `serde_derive`
- `schemars` 0.8.x — JSON Schema emission pra docs
- `thiserror` 1.x — typed errors
- `blake3` 1.x — content hashing pra cache
- `toml` 0.8.x — presets de kinetic captions

**filmkit-ffmpeg (lib):**
- `thiserror` 1.x
- `tokio` (mesmo feature set do binary)

**filmkit-ai (lib):**
- `reqwest` 0.12.x features `["json","multipart","rustls-tls"]`
- `tokio`
- `thiserror`
- `serde` / `serde_json`

### Dev dependencies (workspace-level)
- `insta` 1.x — snapshot tests
- `criterion` 0.5.x — benchmarks (opt-in)
- `tempfile` 3.x — testes L3
- `image` 0.25.x — SSIM comparison em L4
- `pretty_assertions` 1.x — better diffs

### External runtime dependencies
- **FFmpeg ≥ 6.0** na PATH (ou `FILMKIT_FFMPEG` env override)
- **fontconfig** (`fc-list`) pra font lookup system
- **Groq API** pra transcribe (`GROQ_API_KEY` env, config via `filmkit config`)

### Distribuição
- **cargo-dist** ≥ 0.22 — release orchestration
- Targets MVP: `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`
- Homebrew tap: `homebrew-filmkit` repo separado (formula auto-update)
- Shell installer: `curl -LsSf https://.../install.sh | sh`

---

## Conventions

### Linguagem / typing
- **Rust 2024 edition** em todos os crates
- `#![deny(missing_docs)]` em lib crates (filmkit-core, filmkit-ffmpeg, filmkit-ai); warn no binary
- `#![deny(clippy::all, clippy::pedantic)]` com allow-list curto em `.clippy.toml`
- Todo struct pública com `#[derive(Debug)]`; schema types com `#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]`
- Errors: `thiserror` em libs, `anyhow + miette` no binary
- Async: `tokio` multi-thread runtime; `#[tokio::main(flavor = "multi_thread")]` no main

### Validation strategy
- **Schema** validado ao deserializar (`serde` + custom `Deserialize` onde regras complexas)
- **Regras de negócio** em passe separado (`validate::check_project()`) — duration > 0, tracks não-vazias, paths resolvem, etc.
- Errors estruturados, contém layer_id/track_id pra pinpoint

### API (intermediários)
- Formatos JSON estáveis e versionados (`"schema_version": "1.0"`)
- NDJSON para event streams (1 evento por linha)
- TOML para presets de kinetic (toolless pra user editar)

### Commit format
- Convencional (`feat:`, `fix:`, `docs:`, `test:`, `chore:`, `refactor:`)
- Escopo opcional (`feat(schema): ...`)
- Português: ignorar regras de gramática pra ser conciso (match com guidelines do user)
- Cada task = 1 commit; hook pre-commit valida `cargo fmt --check && cargo clippy -- -D warnings && cargo test`

### Env var strategy
- Runtime config lê **nesta ordem de precedência**: flag CLI → env var → config file (`~/.config/filmkit/config.toml`) → default
- Env vars: `GROQ_API_KEY`, `FILMKIT_FFMPEG`, `FILMKIT_CACHE_DIR`, `FILMKIT_LOG`
- Config file gerado por `filmkit config set key value`; versionado

### Project paths (repo structure)
```
~/Projects/film-toolkit/
├── Cargo.toml                          # workspace root
├── Cargo.lock
├── rust-toolchain.toml
├── rustfmt.toml
├── .clippy.toml
├── .github/workflows/
│   ├── ci.yml
│   ├── visual.yml
│   ├── release.yml
│   └── docs.yml
├── crates/
│   ├── filmkit/                        # bin
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── cli.rs                  # clap subcommands
│   │       └── output.rs               # TTY/JSON output mode
│   ├── filmkit-core/                   # lib
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── schema/                 # project.json types
│   │       ├── validate/               # business rules
│   │       ├── ir/                     # flat project IR
│   │       ├── kinetic/                # kinetic caption ASS builder
│   │       │   └── presets/            # *.toml presets
│   │       └── template/               # $slot expansion
│   ├── filmkit-ffmpeg/                 # lib
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── graph/                  # render graph types
│   │       ├── compile/                # IR → filter_complex
│   │       └── exec/                   # subprocess wrapper
│   └── filmkit-ai/                     # lib
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           └── groq.rs                 # Whisper client
├── templates/
│   └── lfc-short.json                  # Learn From Christ template
├── tests/
│   ├── fixtures/                       # clips/áudios curtos
│   └── golden/                         # MP4 de referência pra L4 SSIM
├── docs/
│   ├── book.toml                       # mdbook
│   ├── src/
│   │   ├── SUMMARY.md
│   │   ├── introduction.md
│   │   ├── getting-started.md
│   │   ├── schema.md                   # project.json full spec
│   │   ├── cli-reference.md
│   │   ├── templates.md
│   │   ├── render-pipeline.md
│   │   ├── kinetic-captions.md
│   │   ├── errors.md
│   │   └── faq.md
│   ├── progress.json                   # state tracking
│   ├── task_queue.json
│   ├── decisions.md                    # deviations log
│   └── errors.md                       # error lessons log
├── scripts/
│   ├── next-task.py
│   ├── verify-task.py
│   ├── complete-task.py
│   └── verify-docs.py                  # pre-commit doc freshness check
├── CHANGELOG.md
├── README.md
├── LICENSE
└── .gitignore
```

### Testing strategy (layered)
- **L1 (unit):** cargo test no crate, <100ms total. Schema round-trip, IR logic, validation rules.
- **L2 (snapshot):** insta. Project.json → filter_complex string. `cargo insta review` pra approve.
- **L3 (integration):** FFmpeg real em fixtures pequenas (`tests/fixtures/clip-1s.mp4`). Valida output via ffprobe.
- **L4 (visual regression):** renderiza MVP fixture, compara frames vs `tests/golden/` via SSIM ≥ 0.95. Feature-gated (`--features visual`).

### Git hooks (pre-commit)
- `cargo fmt --check`
- `cargo clippy -- -D warnings`
- `cargo test` (L1+L2+L3)
- `scripts/verify-docs.py` (docs atualizados)
- Hook instalado via `scripts/setup.sh` (primeira clonada)

---

## Security Baseline

CLI tool, não web app. Ameaças relevantes: credential leakage, command injection, path traversal, supply chain, cache poisoning, untrusted project files.

### NUNCA
- **NUNCA logar `GROQ_API_KEY` em stdout/stderr/arquivo de log**, incluindo em backtraces de erro
- **NUNCA commitar `.env`, `~/.config/filmkit/config.toml`, ou qualquer arquivo com secrets** — `.gitignore` cobre `.env*`, `**/config.toml` (user-level, não workspace)
- **NUNCA interpolar string em args de FFmpeg sem escape** — usar `Command::arg()` sempre (lista de args, shell-safe por default); nunca `Command::new("sh").arg("-c").arg(format!(...))`
- **NUNCA escrever em `--out` path sem validar que não é diretório crítico** — rejeitar output em `/`, `/etc`, `/usr`, `/System`, `$HOME` (sem subpath); warn + prompt se sobrescrevendo arquivo existente (override com `--force`)
- **NUNCA seguir symlinks em asset paths sem resolver pra absoluto e validar** — asset deve resolver dentro do project dir ou home (prevenir path traversal se project.json vem de source externa)
- **NUNCA executar FFmpeg filter_complex de input não-validado** — filter_complex string é SEMPRE gerado pelo nosso compiler, nunca vem direto de project.json (schema não expõe filter strings)
- **NUNCA cachear output sem hash completo dos inputs** — cache key inclui conteúdo dos source files (hash), não só paths; previne cache poisoning se dois projects referenciam paths iguais com conteúdos diferentes
- **NUNCA baixar FFmpeg automaticamente** (decisão 5A) — user instala, zero surpresa de network request
- **NUNCA aceitar `project.json` > 10MB** — limite de sanidade, previne DoS via schema bomb
- **NUNCA fazer HTTP request pra domínio não-whitelisted** — Groq (`api.groq.com`) é o único domínio contactado; qualquer outra URL em project.json (ex: asset URL) é REJEITADA, user baixa manualmente

### SEMPRE
- **SEMPRE usar `Command::arg()` com args como lista** — subprocess sem shell
- **SEMPRE validar paths resolvidos antes de abrir** — canonicalize + check que está dentro do project root OU é explicit absolute user-provided
- **SEMPRE sanitizar texto que vira filter_complex** — escape `:`, `\`, `'`, `,` no drawtext text param (FFmpeg filter escape rules); teste L2 com strings adversariais (emoji, quotes, backslash)
- **SEMPRE validar UTF-8 em text/subtitles inputs** — rejeitar bytes inválidos com erro claro
- **SEMPRE usar `rustls-tls`** (não OpenSSL) em reqwest — menos superfície de CVE, cross-compile cleaner
- **SEMPRE pinar dependências em `Cargo.lock`** (committar) — reprodutibilidade de build
- **SEMPRE rodar `cargo audit` em CI** (GitHub Action `rustsec/audit-check`) — falha PR em vulnerabilidade crítica
- **SEMPRE redactar `GROQ_API_KEY` em todo output** — incluindo panic messages; `Debug` impl custom em structs que contêm key
- **SEMPRE verificar FFmpeg version na inicialização** — se < 6.0, warn; se não encontrado, erro com hint
- **SEMPRE validar output extension match codec** — `.mp4` com H.264/AAC; rejeitar extensions inconsistentes

### Lições específicas
- **`Command::env_remove("GROQ_API_KEY")` antes de invocar FFmpeg** — FFmpeg não precisa de key, prevenir leak acidental via filho
- **Cache dir mode 0700** (`~/.cache/filmkit/`) — not world-readable; intermediates podem conter conteúdo sensível
- **`FILMKIT_LOG=debug` NÃO imprime body de requests** — só status code, duration, target URL
- **Errors em `--json` mode têm campo `code` estável** — agentes podem matching; mensagens em `message` podem mudar sem bump de schema
- **Panic em release builds = bug report** — `panic = "abort"` em release profile, stacktrace pra file em `~/.cache/filmkit/crashes/`, hint pra abrir issue

### Supply chain
- **`cargo audit`** no CI bloqueia PR com CVE
- **`cargo deny`** opcional pós-MVP pra enforcement de licenças (reject GPL se quisermos MIT-puro)
- **Sem dependências de crates não-mantidos** — check `last release` < 2 anos em `lib.rs` antes de adotar
- **Preferência a crates `rustsec/` ou dtolnay/** quando possível (baseline de qualidade)
- **Homebrew formula assinada** via GitHub's default signing (sigstore no futuro)

---

## Agent Execution Protocol (Ralph Loop)

Crash-safe, sequential, verifiable. Agente executa uma task por vez, estado persiste entre invocações.

### State files

**`docs/progress.json`** — source of truth de "onde estamos":
```json
{
  "index": 3,
  "total": 26,
  "current_task_id": "task-04",
  "last_completed": "task-03",
  "last_completed_at": "2026-04-17T14:32:00Z",
  "last_commit_sha": "a1b2c3d4"
}
```
Só `complete-task.py` muta este arquivo. Nunca editar manualmente (exceto rollback deliberado via `reset-progress.py` futuro).

**`docs/task_queue.json`** — ordered list, imutável depois de criado:
```json
{
  "schema_version": "1.0",
  "tasks": [
    {
      "id": "task-01",
      "title": "Scaffold Cargo workspace",
      "phase": 1,
      "depends_on": [],
      "inputs": [],
      "outputs": [
        "Cargo.toml",
        "rust-toolchain.toml",
        "crates/filmkit/Cargo.toml",
        "crates/filmkit-core/Cargo.toml",
        "crates/filmkit-ffmpeg/Cargo.toml",
        "crates/filmkit-ai/Cargo.toml"
      ],
      "docs_to_update": ["docs/src/introduction.md", "README.md"],
      "verify": {
        "build": "cargo build --workspace",
        "test": "cargo test --workspace",
        "lint": "cargo clippy --workspace -- -D warnings",
        "fmt": "cargo fmt --check"
      }
    },
    ...
  ]
}
```

**`docs/decisions.md`** — log de desvios do PRD durante execução:
```markdown
## Task 08 — IR implementation deviation (2026-04-19)

**PRD said:** use `Arc<Vec<Layer>>` for shared IR nodes.

**Actually did:** use `Rc<Vec<Layer>>` — no cross-thread sharing yet, saves atomic overhead.

**Reason:** tokio not yet wired for parallel rendering; refactor to Arc when batch render (task 20) lands.

**Impact:** isolated to ir/mod.rs. No public API change.
```

**`docs/errors.md`** — lições de erros encontrados na execução:
```markdown
## FFmpeg 6.0 `zoompan` fps divergence

**Symptom:** L3 test on `kenburns` layer produced 29.97 fps despite canvas.fps = 30.

**Root cause:** `zoompan` default fps is 25; must pass `fps=30` explicitly.

**Fix:** `zoompan=d=...:fps=30:s=WxH` sempre emitir fps do canvas.

**Task:** task-11 (compiler kenburns)
```

### Scripts (`scripts/`)

Três scripts Python, rodados pelo agente no loop. Leem/escrevem os state files, invocam cargo commands, gerenciam git.

**`scripts/next-task.py`** (agente: "qual minha próxima task?")
```python
#!/usr/bin/env python3
"""Print the next task to execute, or DONE if all complete."""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).parent.parent
progress = json.loads((ROOT / "docs/progress.json").read_text())
queue = json.loads((ROOT / "docs/task_queue.json").read_text())

if progress["index"] >= progress["total"]:
    print("DONE")
    sys.exit(0)

task = queue["tasks"][progress["index"]]
print(json.dumps({
    "id": task["id"],
    "title": task["title"],
    "phase": task["phase"],
    "prd_section": f"## Task {progress['index']+1}: {task['title']}",
    "inputs": task["inputs"],
    "outputs": task["outputs"],
    "docs_to_update": task["docs_to_update"],
}, indent=2))
```

**`scripts/verify-task.py`** (agente: "posso começar esta task?")
```python
#!/usr/bin/env python3
"""Verify preconditions for a task: inputs exist, repo builds clean."""
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).parent.parent
task_id = sys.argv[sys.argv.index("--task") + 1]
queue = json.loads((ROOT / "docs/task_queue.json").read_text())
task = next(t for t in queue["tasks"] if t["id"] == task_id)

# 1. Check deps completed
progress = json.loads((ROOT / "docs/progress.json").read_text())
completed_ids = [queue["tasks"][i]["id"] for i in range(progress["index"])]
missing = [d for d in task["depends_on"] if d not in completed_ids]
if missing:
    print(f"BLOCKED: depends on incomplete tasks: {missing}")
    sys.exit(1)

# 2. Check inputs exist
missing_inputs = [p for p in task["inputs"] if not (ROOT / p).exists()]
if missing_inputs:
    print(f"BLOCKED: missing inputs: {missing_inputs}")
    sys.exit(1)

# 3. Check repo builds clean at HEAD
if task["phase"] >= 2:  # phase 1 is scaffold, no build yet
    r = subprocess.run(["cargo", "build", "--workspace"], cwd=ROOT, capture_output=True)
    if r.returncode != 0:
        print(f"BLOCKED: repo does not build at HEAD:\n{r.stderr.decode()}")
        sys.exit(1)

print("READY")
```

**`scripts/complete-task.py`** (agente: "task done")
```python
#!/usr/bin/env python3
"""Finalize a task: run quality gates, update progress, commit."""
import json
import subprocess
import sys
from pathlib import Path
from datetime import datetime, timezone

ROOT = Path(__file__).parent.parent
task_id = sys.argv[sys.argv.index("--task") + 1]
queue = json.loads((ROOT / "docs/task_queue.json").read_text())
progress = json.loads((ROOT / "docs/progress.json").read_text())
task = queue["tasks"][progress["index"]]
assert task["id"] == task_id, f"expected {task['id']}, got {task_id}"

def run(cmd: list[str]) -> None:
    r = subprocess.run(cmd, cwd=ROOT)
    if r.returncode != 0:
        print(f"FAIL: {' '.join(cmd)}")
        sys.exit(1)

# 1. fmt check
run(["cargo", "fmt", "--check"])
# 2. clippy
run(["cargo", "clippy", "--workspace", "--", "-D", "warnings"])
# 3. tests L1+L2+L3
run(["cargo", "test", "--workspace"])
# 4. docs freshness
run(["python", "scripts/verify-docs.py", "--task", task_id])
# 5. git staged check — outputs must be staged
status = subprocess.check_output(["git", "diff", "--cached", "--name-only"]).decode().splitlines()
missing = [o for o in task["outputs"] if o not in status]
if missing:
    print(f"FAIL: outputs not staged: {missing}")
    sys.exit(1)

# 6. commit
commit_msg = f"{task['id']}: {task['title']}"
run(["git", "commit", "-m", commit_msg])

# 7. advance progress
new_progress = {
    "index": progress["index"] + 1,
    "total": progress["total"],
    "current_task_id": queue["tasks"][progress["index"] + 1]["id"] if progress["index"] + 1 < progress["total"] else None,
    "last_completed": task_id,
    "last_completed_at": datetime.now(timezone.utc).isoformat(),
    "last_commit_sha": subprocess.check_output(["git", "rev-parse", "HEAD"]).decode().strip(),
}
(ROOT / "docs/progress.json").write_text(json.dumps(new_progress, indent=2) + "\n")
# amend progress.json into the commit
run(["git", "add", "docs/progress.json"])
run(["git", "commit", "--amend", "--no-edit"])

print(f"COMPLETE: {task_id} ({new_progress['index']}/{new_progress['total']})")
```

**`scripts/verify-docs.py`** (pre-commit hook + complete-task step):
- Lê task definition
- Valida que cada path em `task.docs_to_update` aparece em `git diff --cached --name-only`
- Regras adicionais hardcoded: se `crates/filmkit-core/src/schema/` mudou → `docs/src/schema.md` obrigatório; se `crates/filmkit/src/cli.rs` mudou → `docs/src/cli-reference.md` obrigatório

### Agent Loop (10 steps)

Agente Claude Code cego executa este loop:

```
1. python scripts/next-task.py
   → If "DONE" → stop. PRD completo.
   → Else → stdout JSON com task info.

2. Read PRD section indicated (`prd_section` field) — tem tudo: steps, code samples, verification.

3. python scripts/verify-task.py --task <id>
   → If "BLOCKED: ..." → stop, report blockers. Não continuar.
   → If "READY" → continuar.

4. Implement task following PRD steps exactly.

5. Update docs listed in `docs_to_update` — conteúdo conforme task instruction.

6. Stage all changes: git add <task.outputs[*]> <task.docs_to_update[*]>

7. python scripts/complete-task.py --task <id>
   → Runs: fmt / clippy / test / verify-docs / git commit / advance progress
   → If "FAIL: ..." → NÃO advance progress. Agente debuga, fix, re-stage, retry.
   → If "COMPLETE: task-X (N/total)" → progress advançou, commit feito.

8. Se deviation do PRD foi necessária (improviso, schema ajustado) → append em docs/decisions.md no MESMO commit (etapa 6).

9. Se erro resolvido (debug que rendeu lição) → append em docs/errors.md no MESMO commit.

10. Back to 1.
```

### Guarantees
- **Crash-safe:** progress só avança depois de complete-task.py success. Crash no meio = retry do mesmo task id, não perde lugar.
- **Idempotent:** rerun da mesma task = re-implementa. Se já foi committed, git diff vai mostrar zero changes, complete-task.py falha em "outputs not staged", agente percebe.
- **Verifiable:** verify-task.py checa preconditions antes de queimar horas.
- **Documented:** docs_to_update é enforced. Doc drift não acontece.
- **Quality-gated:** fmt + clippy + test + verify-docs antes de cada commit.
- **Auditable:** decisions.md + errors.md preservam reasoning. Reviewer entende o "why".

---

## Contracts

Types compartilhados = source of truth. Toda task referencia estas definições. Breaking change aqui = bump de `schema_version` + major crate version.

Todas as structs vivem em `filmkit-core/src/schema/`. Serialização JSON via serde, schema JSON emitido via schemars.

### Contract 1: `project.json` — canvas completo

```rust
// filmkit-core/src/schema/project.rs

use serde::{Serialize, Deserialize};
use schemars::JsonSchema;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Project {
    /// Schema version for forward compatibility. Only "1.0" valid in MVP.
    pub schema_version: String,
    /// Human-readable name for the project.
    pub name: String,
    pub canvas: Canvas,
    pub tracks: Vec<Track>,
    #[serde(default)]
    pub assets: Assets,
    #[serde(default)]
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Canvas {
    pub width: u32,       // pixels
    pub height: u32,      // pixels
    pub fps: u32,         // frames per second
    pub duration: f64,    // seconds
    /// Hex color "#RRGGBB" or "#RRGGBBAA".
    pub background: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Track {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: TrackKind,
    pub layers: Vec<Layer>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TrackKind {
    Video,
    Audio,
}

/// Polymorphic layer via "type" discriminator.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Layer {
    Clip(ClipLayer),
    Text(TextLayer),
    Subtitles(SubtitlesLayer),
    Audio(AudioLayer),
    Color(ColorLayer),
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct ClipLayer {
    pub id: Option<String>,
    pub src: PathBuf,
    #[serde(rename = "in")]
    pub in_time: f64,
    pub out: f64,
    pub src_in: Option<f64>,
    pub src_out: Option<f64>,
    #[serde(default)]
    pub transform: Transform,
    pub mask: Option<Mask>,
    pub motion: Option<Motion>,
    pub in_transition: Option<Transition>,
    pub out_transition: Option<Transition>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
pub struct Transform {
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default = "one")]
    pub scale: f64,
    #[serde(default = "one")]
    pub opacity: f64,
    #[serde(default)]
    pub rotation: f64,
}
fn one() -> f64 { 1.0 }

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Mask {
    Oval { width: u32, height: u32, #[serde(default)] feather: f64 },
    Rect { width: u32, height: u32, #[serde(default)] corner_radius: f64, #[serde(default)] feather: f64 },
    Png { src: PathBuf }, // custom alpha PNG
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Motion {
    KenBurns {
        zoom_from: f64,
        zoom_to: f64,
        /// [x1, y1, x2, y2] pan positions in canvas pixels.
        pan: [f64; 4],
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Transition {
    Fade { duration: f64 },
    Crossfade { duration: f64 },
    // pos-MVP: Wipe, Slide, Zoom
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct TextLayer {
    pub id: Option<String>,
    pub value: String,
    #[serde(rename = "in")]
    pub in_time: f64,
    pub out: f64,
    pub style: TextStyle,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct TextStyle {
    pub font: String,             // family name OR file path
    pub size: u32,                // pt
    pub color: String,            // "#RRGGBB"
    #[serde(default)]
    pub stroke: Option<Stroke>,
    #[serde(default = "default_align")]
    pub align: TextAlign,
    pub position: TextPosition,
    #[serde(default)]
    pub margin_y: i32,
    #[serde(default)]
    pub margin_x: i32,
    #[serde(default)]
    pub line_height: Option<f64>,
}
fn default_align() -> TextAlign { TextAlign::Center }

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Stroke {
    pub width: u32,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TextAlign { Left, Center, Right }

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TextPosition { Top, Center, Bottom }

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct SubtitlesLayer {
    pub id: Option<String>,
    pub src: PathBuf,  // .ass or .srt
    #[serde(rename = "in")]
    pub in_time: f64,
    pub out: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct AudioLayer {
    pub id: Option<String>,
    pub src: PathBuf,
    #[serde(rename = "in")]
    pub in_time: f64,
    pub out: f64,
    #[serde(default)]
    pub src_in: Option<f64>,
    #[serde(default)]
    pub src_out: Option<f64>,
    #[serde(default)]
    pub volume_db: f64,
    #[serde(default)]
    pub fade_in: f64,
    #[serde(default)]
    pub fade_out: f64,
    pub duck: Option<Duck>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Duck {
    /// Track id to sidechain against.
    pub sidechain: String,
    pub threshold_db: f64,
    pub ratio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct ColorLayer {
    pub id: Option<String>,
    pub value: String,  // "#RRGGBB[AA]"
    #[serde(rename = "in")]
    pub in_time: f64,
    pub out: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
pub struct Assets {
    #[serde(default)]
    pub fonts: Vec<String>,  // family names OR file paths
    #[serde(default)]
    pub luts: Vec<PathBuf>,  // .cube files
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Default)]
pub struct Metadata {
    pub author: Option<String>,
    pub source: Option<String>,
    pub created: Option<String>,     // ISO 8601
    pub description: Option<String>,
}
```

**JSON example (canonical):** ver `docs/src/schema.md` (mantido na task 05).

### Contract 2: `words.json` — output do transcribe, input do kinetic

```rust
// filmkit-core/src/schema/words.rs

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct WordsFile {
    pub schema_version: String,      // "1.0"
    pub language: String,            // ISO 639-1 code
    pub audio_path: PathBuf,
    pub audio_duration_s: f64,
    pub model: String,               // "whisper-large-v3-turbo"
    pub words: Vec<Word>,
    pub segments: Vec<Segment>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Word {
    pub idx: usize,
    pub word: String,
    pub start: f64,
    pub end: f64,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct Segment {
    pub idx: usize,
    pub text: String,
    pub start: f64,
    pub end: f64,
    pub word_range: [usize; 2],  // [start_idx, end_idx_exclusive]
}
```

### Contract 3: `highlights.json` — input do kinetic pra keyword coloring

```rust
// filmkit-core/src/schema/highlights.rs

use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct HighlightsFile {
    pub schema_version: String,  // "1.0"
    /// Map of color name (preset-defined, e.g. "yellow", "red")
    /// to list of words/phrases (case-insensitive match).
    pub highlights: HashMap<String, Vec<String>>,
    /// Optional: whole-phrase highlights (must match as consecutive word sequence).
    #[serde(default)]
    pub phrases: HashMap<String, Vec<String>>,
}
```

**JSON example:**
```json
{
  "schema_version": "1.0",
  "highlights": {
    "yellow": ["fogueira", "sozinho", "medo", "recusou"],
    "red": ["falsa"]
  },
  "phrases": {
    "yellow": ["não sobreviveria"]
  }
}
```

Matching: case-insensitive, whole-word (não substring). Pontuação ignorada no match.

### Contract 4: Kinetic preset TOML

```toml
# filmkit-core/src/kinetic/presets/lfc.toml
[meta]
name = "lfc"
description = "Learn From Christ style: serif, karaoke chunks, yellow keyword highlight"

[layout]
max_words_per_line = 4
max_chars_per_line = 30
min_chunk_duration_s = 1.5
max_chunk_duration_s = 4.0
break_on_sentence = true

[position]
anchor = "bottom"      # "top" | "center" | "bottom"
margin_v_pct = 30      # percent of canvas height from bottom
align = "center"

[typography]
font = "Playfair Display Bold"
size = 42              # relative to canvas height = 1920; scaled if different
line_height = 1.2

[default_style]
color = "#FFFFFF"
stroke_width = 3
stroke_color = "#000000"
shadow_strength = 1.0

[current_word]
scale = 1.0            # 1.0 = no enlargement (LFC doesn't enlarge)
color = "#FFFFFF"      # same as default unless overridden by highlight

[colors]
yellow = "#FFD700"
red = "#FF4444"
cyan = "#00FFFF"
green = "#00FF00"
```

**Rust type:**
```rust
// filmkit-core/src/kinetic/preset.rs

#[derive(Debug, Clone, Deserialize)]
pub struct KineticPreset {
    pub meta: PresetMeta,
    pub layout: PresetLayout,
    pub position: PresetPosition,
    pub typography: PresetTypography,
    pub default_style: WordStyle,
    pub current_word: CurrentWordStyle,
    pub colors: HashMap<String, String>,
}
```

Carregado via `filmkit-core/src/kinetic/presets/mod.rs`:
- `lfc.toml`, `tiktok.toml`, `minimal.toml` embutidos via `include_str!`
- `--style-file custom.toml` parseia arquivo externo

### Contract 5: NDJSON event stream (output em `--json` ou non-TTY)

Eventos emitidos em stdout, 1 por linha, JSON object. Schema estável `v: 1`.

```rust
// filmkit-core/src/events.rs

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    Start(StartEvent),
    Compile(CompileEvent),
    Ffmpeg(FfmpegEvent),
    Done(DoneEvent),
    Error(ErrorEvent),
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct StartEvent {
    pub v: u32,           // always 1
    pub op: String,       // "render", "transcribe", "kinetic", etc.
    pub project: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CompileEvent {
    pub v: u32,
    pub stage: String,    // "ast" | "ir" | "graph"
    pub pct: u32,         // 0-100 within compile phase
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct FfmpegEvent {
    pub v: u32,
    pub stage: String,    // "encode"
    pub pct: u32,         // 0-100 overall
    pub fps: Option<u32>,
    pub eta_s: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DoneEvent {
    pub v: u32,
    pub output: PathBuf,
    pub duration_s: f64,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ErrorEvent {
    pub v: u32,
    pub code: String,     // stable code, see Contract 6
    pub message: String,
    #[serde(default)]
    pub context: HashMap<String, serde_json::Value>,
    pub hint: Option<String>,
}
```

### Contract 6: Error codes (stable list)

Códigos ESTÁVEIS. Adicionar novos = não-breaking. Renomear/remover = breaking (bump major).

| Code | Meaning | Exit |
|------|---------|------|
| `schema_invalid` | project.json falha validation | 2 |
| `schema_version_unsupported` | schema_version > runtime supports | 2 |
| `missing_asset` | clip/audio/font path não existe | 3 |
| `asset_outside_project` | path resolveu fora de project root (security) | 3 |
| `duration_overflow` | layer out > canvas duration | 2 |
| `duration_invalid` | layer out ≤ in | 2 |
| `track_empty` | track sem layers | 2 |
| `ffmpeg_not_found` | FFmpeg binary não encontrado | 1 |
| `ffmpeg_version_too_old` | FFmpeg < 6.0 | 1 |
| `ffmpeg_encode_failed` | FFmpeg subprocess retornou non-zero | 4 |
| `ffmpeg_filter_invalid` | filter_complex rejeitado pelo FFmpeg (bug do compiler) | 4 |
| `groq_auth_failed` | `GROQ_API_KEY` missing/invalid | 5 |
| `groq_rate_limit` | 429 from Groq | 5 |
| `groq_server_error` | 5xx from Groq | 5 |
| `groq_timeout` | request timeout | 5 |
| `kinetic_preset_unknown` | `--style foo` não existe | 2 |
| `template_slot_missing` | template referencia `$slot.X` e X não está em slots.json | 2 |
| `output_exists` | output path existe e `--force` não foi passado | 3 |
| `output_forbidden` | output path em diretório rejeitado (`/etc` etc) | 3 |
| `cache_corrupt` | cache entry não bate hash (tampering detected) | 1 |
| `internal_error` | bug interno, pede bug report | 1 |

### Contract 7: Exit codes

| Code | Meaning |
|------|---------|
| 0 | Sucesso |
| 1 | Erro genérico / internal |
| 2 | Schema/validation error |
| 3 | I/O error (arquivo, permissão, path) |
| 4 | FFmpeg error (encode falhou) |
| 5 | External API error (Groq) |

Agentes podem matching por exit code pra retry inteligente (retry em 5, abort em 2).

### Contract 8: CLI surface (clap subcommands)

```
filmkit new <project.json> [--size WxH] [--fps N] [--duration S] [--bg COLOR]
filmkit add-clip <project.json> <src> [--track ID] [--in S] [--out S] [--mask TYPE] [--ken-burns] [--x N] [--y N]
filmkit add-text <project.json> --value STR [--persistent | --in S --out S] [--font F] [--size N] [--color C] [--position top|center|bottom]
filmkit add-audio <project.json> <src> [--track ID] [--volume-db N] [--duck] [--duck-sidechain TRACK]
filmkit add-subtitles <project.json> <src.ass>
filmkit transcribe <audio> --out words.json [--language L] [--model M]
filmkit kinetic <words.json> <highlights.json> --style PRESET [--style-file FILE] --out captions.ass
filmkit kinetic --from-markdown <script.md> --audio <audio> --style PRESET --out captions.ass
filmkit render <project.json> --out <output.mp4> [--dry-run] [--force] [--json]
filmkit compile <project.json> [--dry-run]   # prints filter_complex, runs nothing
filmkit config get|set|list
filmkit cache list|clean|path
```

Toda subcommand aceita `--json`, `--quiet`, `--verbose`, `-h/--help`.

**Rule:** qualquer breaking change em CLI = bump major. Adicionar flag opcional = minor. Adicionar subcommand = minor.

---

## Living Documentation

Docs são parte do contrato de cada task — não afterthought. Pre-commit hook bloqueia commit se código de feature mudou e doc relevante não.

### Estrutura `docs/`

```
docs/
├── book.toml                         # mdbook config
├── src/
│   ├── SUMMARY.md                    # mdbook TOC
│   ├── introduction.md               # "o que é filmkit, por que existe"
│   ├── getting-started.md            # install (cargo/brew/sh) + primeira render
│   ├── concepts.md                   # project.json model, tracks/layers mental model
│   ├── cli-reference.md              # TODAS subcommands + flags + examples
│   ├── schema.md                     # project.json spec completa (derivada de Contract 1)
│   ├── templates.md                  # como usar + criar templates; LFC worked example
│   ├── kinetic-captions.md           # transcribe → highlights.json → kinetic → ASS
│   ├── render-pipeline.md            # arquitetura interna (AST → IR → Graph → FFmpeg)
│   ├── errors.md                     # tabela de error codes + exit codes + hints
│   ├── faq.md                        # issues comuns (FFmpeg missing, etc)
│   └── contributing.md               # dev setup, test strategy, release process
├── progress.json                     # state tracking (não é doc, é state)
├── task_queue.json                   # idem
├── decisions.md                      # deviation log (escrito durante execução)
└── errors.md                         # lessons log (escrito durante execução)
```

### mdbook build
- `cargo install mdbook` (task 04 instala)
- `mdbook build docs/` → `docs/book/` (HTML estático)
- Published em GitHub Pages via `docs.yml` workflow
- Theme: default com tweaks em `docs/theme/` (pós-MVP)

### Regras de atualização (enforced por `scripts/verify-docs.py`)

**Código → Doc obrigatório:**

| Se mudou ... | Doc que DEVE estar no commit |
|--------------|------------------------------|
| `crates/filmkit-core/src/schema/**/*.rs` | `docs/src/schema.md` |
| `crates/filmkit/src/cli.rs` | `docs/src/cli-reference.md` |
| `crates/filmkit-core/src/kinetic/**/*.rs` | `docs/src/kinetic-captions.md` |
| `crates/filmkit-core/src/template/**/*.rs` | `docs/src/templates.md` |
| `crates/filmkit-ffmpeg/**/*.rs` | `docs/src/render-pipeline.md` |
| `crates/filmkit-core/src/events.rs` ou `errors.rs` | `docs/src/errors.md` |
| `templates/*.json` | `docs/src/templates.md` |
| `crates/filmkit-core/src/kinetic/presets/*.toml` | `docs/src/kinetic-captions.md` |
| `Cargo.toml` (dep adicionada) | `docs/src/contributing.md` (section "Dependencies") |
| `.github/workflows/release.yml` | `docs/src/contributing.md` (section "Release") |

**Regra de redação (qualquer doc):**
- Seções curtas com headings de 2 níveis máx no body
- Code examples com linguagem marcada (```rust, ```bash, ```json)
- Todo CLI flag tem 1 exemplo
- Todo schema field tem 1 sentence de descrição

### `scripts/verify-docs.py`

Hook pre-commit + step em `complete-task.py`. Lógica:

```python
#!/usr/bin/env python3
"""Verify that docs were updated if code that affects them changed."""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).parent.parent

# Map: glob pattern (staged files) → docs that must also be staged
RULES = [
    ("crates/filmkit-core/src/schema/", "docs/src/schema.md"),
    ("crates/filmkit/src/cli.rs", "docs/src/cli-reference.md"),
    ("crates/filmkit-core/src/kinetic/", "docs/src/kinetic-captions.md"),
    ("crates/filmkit-core/src/template/", "docs/src/templates.md"),
    ("crates/filmkit-ffmpeg/", "docs/src/render-pipeline.md"),
    ("crates/filmkit-core/src/events.rs", "docs/src/errors.md"),
    ("crates/filmkit-core/src/errors.rs", "docs/src/errors.md"),
    ("templates/", "docs/src/templates.md"),
    ("crates/filmkit-core/src/kinetic/presets/", "docs/src/kinetic-captions.md"),
]

staged = subprocess.check_output(
    ["git", "diff", "--cached", "--name-only"]
).decode().splitlines()

violations = []
for pattern, required_doc in RULES:
    touched = any(f.startswith(pattern) for f in staged)
    if touched and required_doc not in staged:
        violations.append(f"  {pattern}* changed → {required_doc} must be in commit")

if violations:
    print("DOCS STALE:")
    print("\n".join(violations))
    print("\nUpdate the docs and re-stage, or pass --no-verify if truly doc-neutral (and justify in commit).")
    sys.exit(1)

print("OK: docs in sync")
sys.exit(0)
```

### Task `docs_to_update` field

Cada task no `task_queue.json` declara EXPLICITAMENTE quais docs atualiza:

```json
{
  "id": "task-05",
  "title": "Schema: Project + Canvas + Track + Layer types",
  "outputs": ["crates/filmkit-core/src/schema/mod.rs", "crates/filmkit-core/src/schema/project.rs", ...],
  "docs_to_update": ["docs/src/schema.md"]
}
```

`complete-task.py` checa que **todos** os `docs_to_update` estão staged. Ausência bloqueia complete.

### Doc generation from code (onde aplicável)

- **CLI reference**: `filmkit --help` tem output canônico. `scripts/gen-cli-docs.py` extrai e injeta em `docs/src/cli-reference.md` entre markers `<!-- CLI-START -->` / `<!-- CLI-END -->`. Rodado antes de commit que muda `cli.rs`.
- **Schema reference**: `filmkit-core` expõe `emit_json_schema()` via schemars. Script gera `docs/src/schema.md` seção "JSON Schema" entre markers, commitado.
- **Error codes**: `filmkit-core/src/errors.rs` tem enum → doctest + `scripts/gen-error-docs.py` emite tabela em `docs/src/errors.md`.

Manual-written sections **não** são regeneradas (introdução, exemplos, guias). Só sections delimitadas por markers.

### Regra de ouro

> Se o comportamento mudou do ponto de vista do usuário (ou do agente consumidor), o doc atualiza no MESMO commit. Código + doc juntos ou nenhum dos dois.

Doc drift é eliminado por construção, não por disciplina.

---

## Tasks

### Phase 1 — Scaffold + infra

### Task 01: Scaffold Cargo workspace

**Inputs:** none (starting from empty directory)
**Outputs:**
- `Cargo.toml` (workspace root)
- `rust-toolchain.toml`
- `rustfmt.toml`
- `.clippy.toml`
- `.gitignore`
- `crates/filmkit/Cargo.toml`
- `crates/filmkit/src/main.rs`
- `crates/filmkit-core/Cargo.toml`
- `crates/filmkit-core/src/lib.rs`
- `crates/filmkit-ffmpeg/Cargo.toml`
- `crates/filmkit-ffmpeg/src/lib.rs`
- `crates/filmkit-ai/Cargo.toml`
- `crates/filmkit-ai/src/lib.rs`
- `README.md`
- `LICENSE` (MIT)
- `CHANGELOG.md`

**Docs to update:** `README.md`, `CHANGELOG.md`

**Step 1: Create workspace root `Cargo.toml`**

```toml
[workspace]
members = ["crates/filmkit", "crates/filmkit-core", "crates/filmkit-ffmpeg", "crates/filmkit-ai"]
resolver = "2"

[workspace.package]
version = "0.1.0"
edition = "2024"
authors = ["Lucas Faria <contatolucasfaria@gmail.com>"]
license = "MIT"
repository = "https://github.com/lucasgrow/film-toolkit"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serde_derive = "1"
schemars = "0.8"
thiserror = "1"
anyhow = "1"
miette = { version = "7", features = ["fancy"] }
clap = { version = "4", features = ["derive"] }
tokio = { version = "1", features = ["rt-multi-thread", "fs", "process", "io-util", "macros"] }
reqwest = { version = "0.12", default-features = false, features = ["json", "multipart", "rustls-tls"] }
blake3 = "1"
toml = "0.8"
indicatif = "0.17"
is-terminal = "0.4"
tempfile = "3"
insta = "1"
pretty_assertions = "1"

[profile.release]
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

**Step 2: Pin toolchain — `rust-toolchain.toml`**

```toml
[toolchain]
channel = "1.82.0"
components = ["rustfmt", "clippy"]
profile = "minimal"
```

**Step 3: Lint config — `.clippy.toml`**

```toml
msrv = "1.82.0"
avoid-breaking-exported-api = false
```

**Step 4: Format config — `rustfmt.toml`**

```toml
edition = "2024"
max_width = 100
imports_granularity = "Module"
group_imports = "StdExternalCrate"
```

**Step 5: Ignore — `.gitignore`**

```
target/
Cargo.lock.bak
*.swp
.DS_Store
.env
.env.*
.idea/
.vscode/
docs/book/
~/.cache/filmkit/  # just in case
```
(Note: `Cargo.lock` is committed for bins — standard Rust practice for binary crates.)

**Step 6: `crates/filmkit/Cargo.toml`**

```toml
[package]
name = "filmkit"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true
description = "CapCut-level CLI video toolkit for agentic Short production"

[[bin]]
name = "filmkit"
path = "src/main.rs"

[dependencies]
filmkit-core = { path = "../filmkit-core" }
filmkit-ffmpeg = { path = "../filmkit-ffmpeg" }
filmkit-ai = { path = "../filmkit-ai" }
clap.workspace = true
anyhow.workspace = true
miette.workspace = true
indicatif.workspace = true
is-terminal.workspace = true
tokio.workspace = true
serde_json.workspace = true
```

**Step 7: `crates/filmkit/src/main.rs`** (minimal stub — real CLI comes in Phase 4)

```rust
//! filmkit — CapCut-level CLI video toolkit.

fn main() -> anyhow::Result<()> {
    println!("filmkit 0.1.0 — scaffold. CLI coming in Phase 4.");
    Ok(())
}
```

**Step 8: `crates/filmkit-core/Cargo.toml`**

```toml
[package]
name = "filmkit-core"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true
description = "Schema, IR, and compilation logic for filmkit"

[dependencies]
serde.workspace = true
serde_json.workspace = true
schemars.workspace = true
thiserror.workspace = true
blake3.workspace = true
toml.workspace = true

[dev-dependencies]
insta.workspace = true
pretty_assertions.workspace = true
```

**Step 9: `crates/filmkit-core/src/lib.rs`**

```rust
//! Core schema, IR, and compilation logic for filmkit.
//!
//! This crate is the library consumed by the `filmkit` binary and any other
//! tool that needs to parse, validate, or transform `project.json` files.

#![deny(missing_docs)]
```

**Step 10: `crates/filmkit-ffmpeg/Cargo.toml`**

```toml
[package]
name = "filmkit-ffmpeg"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true
description = "FFmpeg filter_complex compiler and subprocess executor for filmkit"

[dependencies]
filmkit-core = { path = "../filmkit-core" }
thiserror.workspace = true
tokio.workspace = true
serde.workspace = true
serde_json.workspace = true
```

**Step 11: `crates/filmkit-ffmpeg/src/lib.rs`**

```rust
//! FFmpeg filter_complex compiler and subprocess executor for filmkit.

#![deny(missing_docs)]
```

**Step 12: `crates/filmkit-ai/Cargo.toml`**

```toml
[package]
name = "filmkit-ai"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true
description = "AI integrations (Groq Whisper) for filmkit"

[dependencies]
reqwest.workspace = true
tokio.workspace = true
thiserror.workspace = true
serde.workspace = true
serde_json.workspace = true
```

**Step 13: `crates/filmkit-ai/src/lib.rs`**

```rust
//! AI integrations (Groq Whisper) for filmkit.

#![deny(missing_docs)]
```

**Step 14: `README.md`**

```markdown
# film-toolkit

CapCut-level CLI video toolkit for agentic Short production. Headless, reproducible, composable.

**Status:** 🚧 under development. Do not use in production yet.

## What

A CLI + library that compiles a declarative `project.json` (canvas + tracks + layers) into a rendered MP4. Agnostic — any tool, agent, or human can produce `project.json` and get a video.

First milestone: reproduce Learn From Christ style Shorts (black canvas + oval mask + persistent top overlay + word-by-word kinetic captions with keyword highlighting + narration + music with ducking).

## Requirements

- FFmpeg ≥ 6.0 on PATH
- Rust 1.82+ (for dev only)
- Groq API key (for transcription)

## Install

TBD after first release.

## License

MIT
```

**Step 15: `LICENSE`**
Standard MIT text with copyright `Copyright (c) 2026 Lucas Faria`.

**Step 16: `CHANGELOG.md`**

```markdown
# Changelog

All notable changes to this project will be documented here. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versioning: [SemVer](https://semver.org/).

## [Unreleased]

### Added
- Cargo workspace scaffold with 4 crates (`filmkit`, `filmkit-core`, `filmkit-ffmpeg`, `filmkit-ai`)
- MIT license
- Pinned Rust toolchain 1.82.0
```

**Step N-1: Verify**
```bash
cargo build --workspace
# Expect: compiles with zero warnings, runs
cargo run -p filmkit
# Expect: "filmkit 0.1.0 — scaffold. CLI coming in Phase 4."
cargo fmt --check
# Expect: zero diff
cargo clippy --workspace -- -D warnings
# Expect: zero issues
```

**Step N: Commit**
```bash
git add Cargo.toml Cargo.lock rust-toolchain.toml rustfmt.toml .clippy.toml .gitignore crates/ README.md LICENSE CHANGELOG.md
git commit -m "task-01: scaffold Cargo workspace with 4 crates"
```

---

### Task 02: GitHub Actions CI

**Inputs:** task-01 complete
**Outputs:**
- `.github/workflows/ci.yml`
- `.github/workflows/audit.yml`

**Docs to update:** `docs/src/contributing.md` (create stub if missing, section "CI")

**Step 1: `.github/workflows/ci.yml`**

```yaml
name: CI

on:
  pull_request:
  push:
    branches: [main]

env:
  CARGO_TERM_COLOR: always
  RUST_BACKTRACE: short

jobs:
  fmt:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@master
        with:
          toolchain: 1.82.0
          components: rustfmt
      - run: cargo fmt --all --check

  clippy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@master
        with:
          toolchain: 1.82.0
          components: clippy
      - uses: Swatinem/rust-cache@v2
      - run: cargo clippy --workspace --all-targets -- -D warnings

  test:
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest]
      fail-fast: false
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@master
        with:
          toolchain: 1.82.0
      - uses: Swatinem/rust-cache@v2
      - name: Install FFmpeg (Ubuntu)
        if: matrix.os == 'ubuntu-latest'
        run: sudo apt-get update && sudo apt-get install -y ffmpeg
      - name: Install FFmpeg (macOS)
        if: matrix.os == 'macos-latest'
        run: brew install ffmpeg
      - run: cargo test --workspace

  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@master
        with:
          toolchain: 1.82.0
      - uses: Swatinem/rust-cache@v2
      - run: cargo build --workspace --release
```

**Step 2: `.github/workflows/audit.yml`** (cargo-audit weekly + on PR touching Cargo.*)

```yaml
name: Audit

on:
  schedule:
    - cron: '0 6 * * 1'  # Monday 06:00 UTC
  pull_request:
    paths:
      - '**/Cargo.toml'
      - '**/Cargo.lock'

jobs:
  audit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: rustsec/audit-check@v1.4.1
        with:
          token: ${{ secrets.GITHUB_TOKEN }}
```

**Step 3: Stub `docs/src/contributing.md`**

```markdown
# Contributing

## Dev setup

```bash
git clone https://github.com/lucasgrow/film-toolkit
cd film-toolkit
cargo build
```

Requires FFmpeg ≥ 6.0 on PATH (`brew install ffmpeg` / `apt install ffmpeg`).

## CI

Three workflows:

- `ci.yml` — runs on every PR and push to `main`. Jobs: `fmt`, `clippy`, `test` (Ubuntu + macOS), `build`.
- `audit.yml` — `cargo audit` weekly and on PRs touching `Cargo.toml`/`Cargo.lock`.
- `release.yml` — runs on version tag push; builds release artifacts via `cargo-dist` (added in task 03).

Local: `cargo fmt && cargo clippy && cargo test` before pushing. Pre-commit hook (added in later task) enforces this.

## Dependencies

See `Cargo.toml` workspace section for pinned versions. Add new dependencies at workspace level, not per-crate, unless isolated to one crate.

## Release

TBD (task 03 wires it up).
```

**Step N-1: Verify**
```bash
# Can't run GitHub Actions locally; verify YAML parses
python -c "import yaml; yaml.safe_load(open('.github/workflows/ci.yml'))"
python -c "import yaml; yaml.safe_load(open('.github/workflows/audit.yml'))"
# Expect: no errors
```

**Step N: Commit**
```bash
git add .github/workflows/ docs/src/contributing.md
git commit -m "task-02: GitHub Actions CI (fmt/clippy/test/build + audit)"
```

---

### Task 03: cargo-dist + release workflow

**Inputs:** task-02 complete
**Outputs:**
- `.github/workflows/release.yml` (generated by cargo-dist)
- `Cargo.toml` (modified — add `[workspace.metadata.dist]` section)

**Docs to update:** `docs/src/contributing.md` (replace "TBD" in Release section)

**Step 1: Install cargo-dist locally (dev tool)**
```bash
cargo install cargo-dist --version 0.22.1
```
(Pinned; if CI needs it, `release.yml` installs the same version.)

**Step 2: Initialize cargo-dist**
```bash
cargo dist init
```
Interactive prompts — answer:
- CI: GitHub
- Installers: shell, Homebrew
- Targets: `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`, `x86_64-unknown-linux-musl`
- Hosting: GitHub
- Publish to crates.io: later (skip for now)
- Homebrew tap: `lucasgrow/homebrew-filmkit` (will create repo separately)

This generates/modifies `Cargo.toml` with `[workspace.metadata.dist]` and creates `.github/workflows/release.yml`.

**Step 3: Verify `Cargo.toml` additions**

Expected section (exact values from `cargo dist init`):
```toml
[workspace.metadata.dist]
cargo-dist-version = "0.22.1"
ci = "github"
installers = ["shell", "homebrew"]
tap = "lucasgrow/homebrew-filmkit"
targets = [
  "aarch64-apple-darwin",
  "x86_64-apple-darwin",
  "x86_64-unknown-linux-gnu",
  "x86_64-unknown-linux-musl",
]
pr-run-mode = "plan"
```

**Step 4: Inspect `.github/workflows/release.yml`**
- Triggered by `push` of tag matching `v[0-9]+.*`
- Builds all targets in matrix
- Creates GitHub Release with artifacts + generated notes
- Updates Homebrew tap

Do NOT modify unless cargo-dist output has issues. Re-run `cargo dist init` if needed.

**Step 5: Update `docs/src/contributing.md` Release section**

Replace "TBD" with:

```markdown
## Release

Releases are produced by `cargo-dist` on tag push.

### Process

1. Update `CHANGELOG.md` — move items from `## [Unreleased]` to `## [X.Y.Z] — YYYY-MM-DD`.
2. Bump version in workspace `Cargo.toml` `[workspace.package] version`.
3. Commit: `git commit -m "chore: release vX.Y.Z"`
4. Tag: `git tag vX.Y.Z`
5. Push: `git push origin main --tags`

`release.yml` builds for 4 targets, creates GitHub Release with:
- `.tar.xz` per target
- Shell installer (`curl -LsSf .../install.sh | sh`)
- Homebrew formula update (in `lucasgrow/homebrew-filmkit` repo)
- Checksums

### Schema versioning

`project.json` `schema_version` is decoupled from crate version. Breaking schema changes require both bumps. See `docs/src/schema.md` for rules.
```

**Step N-1: Verify**
```bash
cargo dist plan
# Expect: shows targets that would build, no errors
cargo build --workspace
# Expect: still compiles
```

**Step N: Commit**
```bash
git add Cargo.toml .github/workflows/release.yml docs/src/contributing.md
git commit -m "task-03: cargo-dist release workflow"
```

---

### Task 04: mdbook docs scaffold

**Inputs:** task-03 complete
**Outputs:**
- `docs/book.toml`
- `docs/src/SUMMARY.md`
- `docs/src/introduction.md`
- `docs/src/getting-started.md`
- `docs/src/concepts.md` (stub)
- `docs/src/cli-reference.md` (stub)
- `docs/src/schema.md` (stub)
- `docs/src/templates.md` (stub)
- `docs/src/kinetic-captions.md` (stub)
- `docs/src/render-pipeline.md` (stub)
- `docs/src/errors.md` (stub)
- `docs/src/faq.md` (stub)
- `.github/workflows/docs.yml`
- `scripts/next-task.py`, `scripts/verify-task.py`, `scripts/complete-task.py`, `scripts/verify-docs.py`, `scripts/setup.sh`
- `docs/progress.json`, `docs/task_queue.json`, `docs/decisions.md` (empty), `docs/errors.md` (empty)

**Docs to update:** all stubs created in this task (bootstrapping)

**Step 1: `docs/book.toml`**

```toml
[book]
title = "film-toolkit"
authors = ["Lucas Faria"]
language = "en"
multilingual = false
src = "src"

[build]
build-dir = "book"

[output.html]
site-url = "/film-toolkit/"
git-repository-url = "https://github.com/lucasgrow/film-toolkit"
edit-url-template = "https://github.com/lucasgrow/film-toolkit/edit/main/docs/{path}"
```

**Step 2: `docs/src/SUMMARY.md`**

```markdown
# Summary

- [Introduction](introduction.md)
- [Getting Started](getting-started.md)
- [Concepts](concepts.md)

# Reference

- [CLI Reference](cli-reference.md)
- [Project Schema](schema.md)
- [Templates](templates.md)
- [Kinetic Captions](kinetic-captions.md)
- [Render Pipeline](render-pipeline.md)
- [Errors](errors.md)

# Help

- [FAQ](faq.md)
- [Contributing](contributing.md)
```

**Step 3: `docs/src/introduction.md`**

```markdown
# Introduction

`filmkit` is a CapCut-level CLI video toolkit for agentic Short production.

## Design principles

- **Declarative:** describe what you want (`project.json`), not how to FFmpeg it.
- **Headless:** no browser, no GUI. Runs in CI, cron, agent loops.
- **Single render:** primitives mutate a project file; only `render` encodes, once, at the end. Maximum quality.
- **Composable:** templates + primitives. Reusable style presets.
- **Agnostic:** JSON in, MP4 out. Any tool, agent, or human can drive it.

## When to use `filmkit`

- Generating Shorts/Reels/TikToks from scripts programmatically
- Reproducible pipelines (same input → same output)
- Batch production (render 100 Shorts in parallel)
- Agent-driven workflows (LLM picks scenes, builds project.json, renders)

## When NOT to use `filmkit`

- Manual color grading (use DaVinci)
- Multi-camera complex edits (use Premiere/FCP)
- Real-time preview (this is headless)

## Status

🚧 Under development. See [CHANGELOG](https://github.com/lucasgrow/film-toolkit/blob/main/CHANGELOG.md).
```

**Step 4: `docs/src/getting-started.md`**

```markdown
# Getting Started

## Install

**macOS / Linux (shell installer):**
```bash
curl -LsSf https://github.com/lucasgrow/film-toolkit/releases/latest/download/filmkit-installer.sh | sh
```

**Homebrew (macOS):**
```bash
brew tap lucasgrow/filmkit
brew install filmkit
```

**From source:**
```bash
git clone https://github.com/lucasgrow/film-toolkit
cd film-toolkit
cargo install --path crates/filmkit
```

## Prerequisites

- **FFmpeg ≥ 6.0** on PATH. Verify: `ffmpeg -version`
- **Groq API key** for transcription: `export GROQ_API_KEY=gsk_...` or `filmkit config set groq.api_key gsk_...`

## First render

TBD — available after Phase 5 complete. Placeholder for flow: `filmkit new` → `filmkit add-clip` → `filmkit add-audio` → `filmkit render`.
```

**Step 5: Stubs (all follow same pattern)**

Each stub file has:

```markdown
# <Title>

🚧 TBD — populated by task-XX.
```

Replace `<Title>` and `task-XX` per file.

**Step 6: `.github/workflows/docs.yml`**

```yaml
name: Docs

on:
  push:
    branches: [main]
    paths:
      - 'docs/**'
      - '.github/workflows/docs.yml'

permissions:
  contents: read
  pages: write
  id-token: write

jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Install mdbook
        run: cargo install mdbook --version 0.4.40
      - run: mdbook build docs/
      - uses: actions/upload-pages-artifact@v3
        with:
          path: docs/book
  deploy:
    needs: build
    runs-on: ubuntu-latest
    environment:
      name: github-pages
      url: ${{ steps.deployment.outputs.page_url }}
    steps:
      - uses: actions/deploy-pages@v4
        id: deployment
```

**Step 7: Write Ralph Loop scripts**

Copy code from **Agent Execution Protocol** section of this PRD. Create:
- `scripts/next-task.py` — exact code from PRD section
- `scripts/verify-task.py` — exact code from PRD section
- `scripts/complete-task.py` — exact code from PRD section
- `scripts/verify-docs.py` — exact code from Living Documentation section

All with `#!/usr/bin/env python3` shebang and `chmod +x`.

**Step 8: `scripts/setup.sh`** (first-time dev setup)

```bash
#!/usr/bin/env bash
set -euo pipefail

echo "Installing git pre-commit hook..."
cat > .git/hooks/pre-commit <<'EOF'
#!/usr/bin/env bash
set -e
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
python3 scripts/verify-docs.py
EOF
chmod +x .git/hooks/pre-commit
echo "Pre-commit hook installed."

echo "Verifying FFmpeg..."
if ! command -v ffmpeg &> /dev/null; then
    echo "ERROR: FFmpeg not found. Install via 'brew install ffmpeg' or 'apt install ffmpeg'."
    exit 1
fi
FFMPEG_VERSION=$(ffmpeg -version | head -1 | sed -E 's/.*version ([0-9.]+).*/\1/')
echo "FFmpeg $FFMPEG_VERSION found."

echo "Ready. Run: cargo build --workspace"
```
`chmod +x scripts/setup.sh`.

**Step 9: `docs/progress.json`**

```json
{
  "index": 4,
  "total": 26,
  "current_task_id": "task-05",
  "last_completed": "task-04",
  "last_completed_at": "YYYY-MM-DDTHH:MM:SSZ",
  "last_commit_sha": "PLACEHOLDER"
}
```
(Agent fills real timestamp and SHA on complete.)

**Step 10: `docs/task_queue.json`**

Extract task definitions from this PRD's Tasks section into JSON. Each task object has `id`, `title`, `phase`, `depends_on`, `inputs`, `outputs`, `docs_to_update`. Script `scripts/gen-task-queue.py` can generate it from PRD markdown — but for MVP, hand-write after PRD finalized.

**Step 11: `docs/decisions.md`** (empty scaffolding)

```markdown
# Decisions Log

Deviations from the PRD during execution. Append-only. Each entry:

## Task XX — <summary> (YYYY-MM-DD)

**PRD said:** ...

**Actually did:** ...

**Reason:** ...

**Impact:** ...

---
```

**Step 12: `docs/errors.md`** (empty scaffolding)

```markdown
# Errors Lessons Log

Issues encountered during execution + resolution. Append-only.

## <Symptom headline>

**Symptom:** ...

**Root cause:** ...

**Fix:** ...

**Task:** task-XX

---
```

**Step N-1: Verify**
```bash
cargo install mdbook --version 0.4.40  # if not installed
mdbook build docs/
# Expect: successful build, no broken links warning
python3 scripts/next-task.py
# Expect: JSON with task-05 info
python3 -c "import json; json.load(open('docs/task_queue.json'))"
# Expect: valid JSON
```

**Step N: Commit**
```bash
git add docs/ .github/workflows/docs.yml scripts/
git commit -m "task-04: mdbook scaffold, Ralph Loop scripts, state files"
```

---

### ⏸️ CHECKPOINT — Phase 1 complete

Infra ready: workspace builds, CI green, release workflow wired, docs publishing to Pages, Ralph Loop operational.

---

### Phase 2 — Core schema + IR

### Task 05: Schema types (Project, Canvas, Track, 5 Layer variants)

**Inputs:** task-04 complete
**Outputs:**
- `crates/filmkit-core/src/schema/mod.rs`
- `crates/filmkit-core/src/schema/project.rs`
- `crates/filmkit-core/src/schema/layer.rs`
- `crates/filmkit-core/src/schema/mask.rs`
- `crates/filmkit-core/src/schema/motion.rs`
- `crates/filmkit-core/src/schema/transform.rs`
- `crates/filmkit-core/src/schema/transition.rs`
- `crates/filmkit-core/src/lib.rs` (modified — re-export `schema`)

**Docs to update:** `docs/src/schema.md`

**Step 1: Create `schema/` module tree**
- `schema/mod.rs`: declares submodules + re-exports top-level types
- Copy Rust type definitions from **Contract 1** in this PRD verbatim into respective files
- Organize: `Project`/`Canvas`/`Track`/`TrackKind`/`Assets`/`Metadata` → `project.rs`; `Layer`/`ClipLayer`/`TextLayer`/`TextStyle`/`SubtitlesLayer`/`AudioLayer`/`Duck`/`ColorLayer`/`Stroke`/`TextAlign`/`TextPosition` → `layer.rs`; `Mask` → `mask.rs`; `Motion` → `motion.rs`; `Transform` → `transform.rs`; `Transition` → `transition.rs`

**Step 2: `crates/filmkit-core/src/lib.rs`**

```rust
//! Core schema, IR, and compilation logic for filmkit.
#![deny(missing_docs)]

pub mod schema;
```

**Step 3: Each struct/enum gets `#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]` and a `///` doc comment.** Copy exact type signatures from Contract 1.

**Step 4: `docs/src/schema.md`** — replace stub with full schema doc

Populate with:
- "## Overview" section explaining `project.json` purpose (copy from design doc)
- "## JSON Schema" section with auto-generated schema between markers `<!-- SCHEMA-START -->` / `<!-- SCHEMA-END -->` — emit via `schemars::schema_for!(Project)`, but for task 05 we hand-paste initial snapshot; `scripts/gen-schema-doc.py` will regenerate in a later task
- "## Layer types" subsections: Clip, Text, Subtitles, Audio, Color — each with 1 JSON example + field table
- "## Canvas" with width/height/fps/duration/background rules
- "## Tracks" explaining z-index via ordering
- "## schema_version" rules (MVP = `"1.0"` only; runtime rejects others with `schema_version_unsupported`)

**Step N-1: Verify**
```bash
cargo build -p filmkit-core
# Expect: compiles, zero warnings
cargo doc -p filmkit-core --no-deps
# Expect: no broken rustdoc links, every public item documented
```

**Step N: Commit**
```bash
git add crates/filmkit-core/src/ docs/src/schema.md
git commit -m "task-05: schema types (Project, Canvas, Track, 5 layer variants)"
```

---

### Task 06: Schema round-trip tests + insta snapshots

**Inputs:** task-05 complete
**Outputs:**
- `crates/filmkit-core/src/schema/tests.rs` (new)
- `crates/filmkit-core/tests/snapshots/` (insta output dir, committed)
- `crates/filmkit-core/tests/fixtures/schema/` (JSON fixtures):
  - `minimal.json`, `lfc-short.json`, `all-layers.json`, `with-templates.json`

**Docs to update:** `docs/src/schema.md` (add "Examples" subsection linking to fixtures)

**Step 1: Fixture `minimal.json`**

```json
{
  "schema_version": "1.0",
  "name": "minimal",
  "canvas": {"width": 1080, "height": 1920, "fps": 30, "duration": 5.0, "background": "#000000"},
  "tracks": [
    {"id": "main", "type": "video", "layers": [
      {"type": "color", "value": "#FFFFFF", "in": 0.0, "out": 5.0}
    ]}
  ]
}
```

**Step 2: Fixture `all-layers.json`** — exercise every layer variant, every optional field, every Mask/Motion/Transition variant. ~80 lines JSON.

**Step 3: Fixture `lfc-short.json`** — reproduce the Francisco-Sultan short structure (8 clip layers + 1 persistent text + 1 subtitles + 2 audio with duck). Use paths relative to `tests/fixtures/schema/` even if they don't exist (this test doesn't resolve paths).

**Step 4: Round-trip test**

```rust
// crates/filmkit-core/src/schema/tests.rs
use super::*;
use pretty_assertions::assert_eq;

fn load(name: &str) -> String {
    std::fs::read_to_string(format!("tests/fixtures/schema/{name}")).unwrap()
}

#[test]
fn minimal_round_trips() {
    let json = load("minimal.json");
    let project: Project = serde_json::from_str(&json).unwrap();
    let re = serde_json::to_string_pretty(&project).unwrap();
    let re_parsed: Project = serde_json::from_str(&re).unwrap();
    assert_eq!(project, re_parsed);
}

#[test]
fn all_layers_round_trips() { /* same pattern */ }

#[test]
fn lfc_short_round_trips() { /* same pattern */ }
```

**Step 5: Snapshot tests (insta) — serialized form is stable**

```rust
#[test]
fn snapshot_minimal() {
    let json = load("minimal.json");
    let project: Project = serde_json::from_str(&json).unwrap();
    insta::assert_json_snapshot!(project);
}
```

**Step 6: Run and approve snapshots**

```bash
cargo test -p filmkit-core
# First run: snapshots fail (new). Approve:
cargo install cargo-insta --version 1.40.0
cargo insta review
# Or: cargo insta accept
```

Commit `.snap` files in `crates/filmkit-core/src/snapshots/`.

**Step N-1: Verify**
```bash
cargo test -p filmkit-core
# Expect: all tests pass
```

**Step N: Commit**
```bash
git add crates/filmkit-core/src/schema/tests.rs crates/filmkit-core/tests/fixtures/ crates/filmkit-core/src/snapshots/ docs/src/schema.md
git commit -m "task-06: schema round-trip + insta snapshot tests"
```

---

### Task 07: Validation rules + typed errors

**Inputs:** task-06 complete
**Outputs:**
- `crates/filmkit-core/src/errors.rs` (new — all typed errors per Contract 6)
- `crates/filmkit-core/src/validate/mod.rs` (new)
- `crates/filmkit-core/src/validate/project.rs`
- `crates/filmkit-core/src/validate/paths.rs`
- `crates/filmkit-core/src/validate/tests.rs`
- `crates/filmkit-core/src/lib.rs` (modified — export `errors`, `validate`)

**Docs to update:** `docs/src/errors.md`

**Step 1: `errors.rs` with full enum from Contract 6**

```rust
//! Typed errors for filmkit-core.
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    #[error("schema invalid: {0}")]
    SchemaInvalid(String),

    #[error("schema_version {found} is unsupported (supported: {supported})")]
    SchemaVersionUnsupported { found: String, supported: String },

    #[error("missing asset: {path} (referenced by {referenced_by})")]
    MissingAsset { path: PathBuf, referenced_by: String },

    #[error("asset {path} resolves outside project root {project_root}")]
    AssetOutsideProject { path: PathBuf, project_root: PathBuf },

    #[error("layer {layer_id} on track {track_id}: out={out} exceeds canvas duration {canvas_duration}")]
    DurationOverflow { layer_id: String, track_id: String, out: f64, canvas_duration: f64 },

    #[error("layer {layer_id}: out ({out}) must be > in ({in_time})")]
    DurationInvalid { layer_id: String, in_time: f64, out: f64 },

    #[error("track {track_id} has no layers")]
    TrackEmpty { track_id: String },

    #[error("kinetic preset '{name}' not found")]
    KineticPresetUnknown { name: String },

    #[error("template slot '{slot}' not provided")]
    TemplateSlotMissing { slot: String },

    // ... continue with all codes from Contract 6 ...
}

impl Error {
    /// Stable error code (matches Contract 6).
    pub fn code(&self) -> &'static str {
        match self {
            Error::SchemaInvalid(_) => "schema_invalid",
            Error::SchemaVersionUnsupported { .. } => "schema_version_unsupported",
            Error::MissingAsset { .. } => "missing_asset",
            // ...
        }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
```

**Step 2: `validate/project.rs`** — takes `&Project`, returns `Result<()>`

```rust
use crate::errors::{Error, Result};
use crate::schema::*;

const SUPPORTED_SCHEMA_VERSION: &str = "1.0";

pub fn validate_project(project: &Project) -> Result<()> {
    if project.schema_version != SUPPORTED_SCHEMA_VERSION {
        return Err(Error::SchemaVersionUnsupported {
            found: project.schema_version.clone(),
            supported: SUPPORTED_SCHEMA_VERSION.to_string(),
        });
    }
    if project.canvas.duration <= 0.0 {
        return Err(Error::SchemaInvalid("canvas.duration must be > 0".to_string()));
    }
    for track in &project.tracks {
        if track.layers.is_empty() {
            return Err(Error::TrackEmpty { track_id: track.id.clone() });
        }
        for (idx, layer) in track.layers.iter().enumerate() {
            let (in_time, out) = layer_times(layer);
            let id = layer_id(layer, idx, &track.id);
            if out <= in_time {
                return Err(Error::DurationInvalid { layer_id: id, in_time, out });
            }
            if out > project.canvas.duration {
                return Err(Error::DurationOverflow {
                    layer_id: id,
                    track_id: track.id.clone(),
                    out,
                    canvas_duration: project.canvas.duration,
                });
            }
        }
    }
    Ok(())
}

fn layer_times(layer: &Layer) -> (f64, f64) {
    match layer {
        Layer::Clip(l) => (l.in_time, l.out),
        Layer::Text(l) => (l.in_time, l.out),
        Layer::Subtitles(l) => (l.in_time, l.out),
        Layer::Audio(l) => (l.in_time, l.out),
        Layer::Color(l) => (l.in_time, l.out),
    }
}

fn layer_id(layer: &Layer, idx: usize, track_id: &str) -> String {
    match layer {
        Layer::Clip(l) => l.id.clone().unwrap_or_else(|| format!("{track_id}[{idx}]")),
        // similar for other variants
        _ => format!("{track_id}[{idx}]"),
    }
}
```

**Step 3: `validate/paths.rs`** — resolves + validates all file references relative to project dir

```rust
use crate::errors::{Error, Result};
use crate::schema::*;
use std::path::{Path, PathBuf};

pub fn validate_and_resolve_paths(project: &Project, project_path: &Path) -> Result<ResolvedProject> {
    let project_root = project_path.parent()
        .ok_or_else(|| Error::SchemaInvalid("project.json must have a parent dir".to_string()))?
        .canonicalize()
        .map_err(|e| Error::SchemaInvalid(format!("cannot canonicalize project root: {e}")))?;

    // For each Layer with a `src` field:
    //   1. If absolute, use as-is
    //   2. Else, join with project_root
    //   3. canonicalize — fails if missing → MissingAsset
    //   4. Check starts_with(project_root) OR user home — else AssetOutsideProject

    // Returns ResolvedProject with all paths absolute + validated.
    todo!()
}

pub struct ResolvedProject {
    pub project: Project,
    pub project_root: PathBuf,
}
```

**Step 4: Tests — `validate/tests.rs`** — cover every error variant with a failing fixture

```rust
#[test]
fn duration_invalid_is_rejected() {
    let mut project: Project = serde_json::from_str(include_str!("../../tests/fixtures/schema/minimal.json")).unwrap();
    project.tracks[0].layers[0] = Layer::Color(ColorLayer {
        id: None, value: "#FFF".into(), in_time: 5.0, out: 3.0
    });
    let err = validate_project(&project).unwrap_err();
    assert_eq!(err.code(), "duration_invalid");
}
// ... one test per error code
```

**Step 5: `docs/src/errors.md`** — replace stub, populate with full table from Contract 6 + 1 example per code + hints

**Step N-1: Verify**
```bash
cargo test -p filmkit-core
# Expect: all tests pass
cargo clippy -p filmkit-core -- -D warnings
```

**Step N: Commit**
```bash
git add crates/filmkit-core/src/errors.rs crates/filmkit-core/src/validate/ crates/filmkit-core/src/lib.rs docs/src/errors.md
git commit -m "task-07: validation rules + typed errors (per Contract 6)"
```

---

### Task 08: IR — flat project representation + template expansion

**Inputs:** task-07 complete
**Outputs:**
- `crates/filmkit-core/src/ir/mod.rs`
- `crates/filmkit-core/src/ir/flat.rs`
- `crates/filmkit-core/src/template/mod.rs`
- `crates/filmkit-core/src/template/expand.rs`
- `crates/filmkit-core/src/template/tests.rs`

**Docs to update:** `docs/src/templates.md`, `docs/src/render-pipeline.md`

**Step 1: IR types — `ir/flat.rs`**

```rust
//! Flat Project IR: schema types resolved, templates expanded, paths canonicalized.
//! IR is consumed by `filmkit-ffmpeg` to build the Render Graph.

use crate::schema::*;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct FlatProject {
    pub canvas: Canvas,
    pub tracks: Vec<FlatTrack>,
    pub project_root: PathBuf,
    pub fps: u32,
    pub duration: f64,
}

#[derive(Debug, Clone)]
pub struct FlatTrack {
    pub id: String,
    pub kind: TrackKind,
    pub index: usize,  // z-index (0 = bottom)
    pub layers: Vec<FlatLayer>,
}

#[derive(Debug, Clone)]
pub struct FlatLayer {
    pub id: String,  // always Some, synthesized if missing
    pub kind: LayerKind,
    pub in_time: f64,
    pub out: f64,
    // ... and variant-specific fields lifted to top for ergonomics
}

// etc.
```

**Step 2: Compile from `Project` → `FlatProject`**

```rust
impl FlatProject {
    pub fn from_project(project: Project, project_root: PathBuf) -> Result<Self> {
        // 1. validate(&project)
        // 2. resolve paths
        // 3. synthesize missing layer IDs
        // 4. flatten
    }
}
```

**Step 3: Template expansion — `template/expand.rs`**

Support:
- `$slot.name` scalar substitution (string or number)
- `{"$for_each": "$slot.clips", "as": "c", "template": {...}}` array expansion

```rust
pub fn expand_template(
    template: &serde_json::Value,
    slots: &serde_json::Value,
) -> Result<serde_json::Value> {
    // recursive walk of JSON tree
    // replace "$slot.x" strings
    // expand "$for_each" objects
    todo!()
}
```

Test cases:
- Scalar: `{"value": "$slot.hook_text"}` + slots `{"hook_text": "hello"}` → `{"value": "hello"}`
- Array: `{"$for_each": "$slot.clips", "as": "c", "template": {"src": "$c.src"}}` + slots `{"clips": [{"src": "a.mp4"}, {"src": "b.mp4"}]}` → `[{"src": "a.mp4"}, {"src": "b.mp4"}]`
- Missing slot: returns `Error::TemplateSlotMissing`

**Step 4: Tests — `template/tests.rs`** — at least 10 cases covering every feature + every error

**Step 5: `docs/src/templates.md`** — full spec + 3 examples (scalar, for_each, nested)

**Step 6: `docs/src/render-pipeline.md`** — populate "IR" section explaining AST → IR transform

**Step N-1: Verify**
```bash
cargo test -p filmkit-core
cargo clippy -p filmkit-core -- -D warnings
```

**Step N: Commit**
```bash
git add crates/filmkit-core/src/ir/ crates/filmkit-core/src/template/ docs/src/templates.md docs/src/render-pipeline.md
git commit -m "task-08: IR (flat project) + template expansion engine"
```

---

### Task 09: IR snapshot tests + template worked examples

**Inputs:** task-08 complete
**Outputs:**
- `crates/filmkit-core/src/ir/tests.rs`
- `crates/filmkit-core/tests/fixtures/templates/lfc-template.json`
- `crates/filmkit-core/tests/fixtures/templates/lfc-slots.json`
- `crates/filmkit-core/src/snapshots/` (new `.snap` files)

**Docs to update:** `docs/src/templates.md` (LFC worked example)

**Step 1: LFC template fixture** — copy skeleton from design doc Section 2 "Templates" into `lfc-template.json`

**Step 2: LFC slots fixture** — representative slots for Francisco-Sultan short

```json
{
  "duration": 37.0,
  "hook_text": "UM FRADE ENTROU SOZINHO\nNO ACAMPAMENTO DO SULTÃO.\nSEM ARMAS. SÓ UMA PROPOSTA.",
  "narration": "audio/narr.mp3",
  "trilha": "audio/trilha.mp3",
  "ass_file": "captions.ass",
  "clips": [
    {"src": "clips/shot-01.mp4", "in": 0.0, "out": 4.0},
    {"src": "clips/shot-02.mp4", "in": 4.0, "out": 9.0},
    {"src": "clips/shot-03a.mp4", "in": 9.0, "out": 13.0},
    {"src": "clips/shot-03c.mp4", "in": 16.0, "out": 19.0},
    {"src": "clips/shot-05.mp4", "in": 23.0, "out": 26.0},
    {"src": "clips/shot-06.mp4", "in": 26.0, "out": 33.0},
    {"src": "clips/shot-07.mp4", "in": 33.0, "out": 37.0}
  ]
}
```

**Step 3: Snapshot tests**

```rust
#[test]
fn lfc_template_expands() {
    let template: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/templates/lfc-template.json"
    )).unwrap();
    let slots: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/templates/lfc-slots.json"
    )).unwrap();
    let expanded = expand_template(&template, &slots).unwrap();
    insta::assert_json_snapshot!(expanded);
}

#[test]
fn lfc_expanded_parses_as_project() {
    let template: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/templates/lfc-template.json"
    )).unwrap();
    let slots: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/templates/lfc-slots.json"
    )).unwrap();
    let expanded = expand_template(&template, &slots).unwrap();
    let project: Project = serde_json::from_value(expanded).unwrap();
    validate_project(&project).unwrap();
}

#[test]
fn project_to_ir_roundtrip() {
    let project: Project = /* ... lfc ... */;
    let ir = FlatProject::from_project(project, "/tmp/lfc".into()).unwrap();
    insta::assert_debug_snapshot!(ir);
}
```

**Step 4: Run `cargo insta review` + commit snapshots**

**Step 5: `docs/src/templates.md`** — append "## Worked Example: Learn From Christ" with:
- Link to fixture files
- Step-by-step: write slots.json, run `filmkit render --template lfc-short --slots slots.json`
- Note: CLI command doesn't exist yet (wired in Phase 4); this is documentation of intent

**Step N-1: Verify**
```bash
cargo test -p filmkit-core
# Expect: all snapshot + logic tests pass
```

**Step N: Commit**
```bash
git add crates/filmkit-core/src/ir/tests.rs crates/filmkit-core/tests/fixtures/templates/ crates/filmkit-core/src/snapshots/ docs/src/templates.md
git commit -m "task-09: IR + template snapshot tests + LFC worked example"
```

---

### ⏸️ CHECKPOINT — Phase 2 complete

Schema typed, validated, IR compiled, template engine working. `filmkit-core` builds, fully tested. No FFmpeg touched yet.

---

### Phase 3 — FFmpeg compiler

### Task 10: Render Graph types

**Inputs:** task-09 complete
**Outputs:**
- `crates/filmkit-ffmpeg/src/graph/mod.rs`
- `crates/filmkit-ffmpeg/src/graph/node.rs`
- `crates/filmkit-ffmpeg/src/graph/edge.rs`
- `crates/filmkit-ffmpeg/src/graph/stream.rs`

**Docs to update:** `docs/src/render-pipeline.md`

**Step 1: Graph types**

```rust
//! Render Graph: intermediate between IR and FFmpeg filter_complex string.
//! Nodes are effects, edges are media streams labeled with FFmpeg's [name] syntax.

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct RenderGraph {
    pub inputs: Vec<InputFile>,   // -i args
    pub nodes: Vec<Node>,
    pub output_video: StreamLabel,
    pub output_audio: StreamLabel,
}

#[derive(Debug, Clone)]
pub struct InputFile {
    pub index: usize,  // FFmpeg input index (-i <idx>:v, -i <idx>:a)
    pub path: PathBuf,
    pub src_in: Option<f64>,   // trim start
    pub src_out: Option<f64>,  // trim end
}

#[derive(Debug, Clone)]
pub struct Node {
    pub id: String,
    pub op: Op,
    pub inputs: Vec<StreamLabel>,
    pub outputs: Vec<StreamLabel>,
}

#[derive(Debug, Clone)]
pub enum Op {
    // video ops
    Scale { width: u32, height: u32 },
    Crop { x: i32, y: i32, width: u32, height: u32 },
    Pad { width: u32, height: u32, x: i32, y: i32, color: String },
    Overlay { x: i32, y: i32 },
    Format { pix_fmt: String },
    Setsar { ratio: String },
    Trim { start: f64, end: f64 },
    Setpts { expr: String },
    ZoomPan { z_expr: String, x_expr: String, y_expr: String, d: u32, fps: u32, w: u32, h: u32 },
    AlphaMerge,  // for mask application
    GeqOval { width: u32, height: u32, feather: f64 },  // generates oval alpha
    DrawText { text: String, fontfile: PathBuf, fontsize: u32, fontcolor: String, x: String, y: String, enable: String, stroke_w: u32, stroke_color: String },
    Subtitles { path: PathBuf, fontsdir: Option<PathBuf>, force_style: String },
    ColorSrc { color: String, width: u32, height: u32, fps: u32, duration: f64 },
    Fade { fade_type: FadeType, start: f64, duration: f64 },
    Xfade { transition: String, duration: f64, offset: f64 },

    // audio ops
    ATrim { start: f64, end: f64 },
    ASetpts { expr: String },
    Volume { db: f64 },
    AFade { fade_type: FadeType, start: f64, duration: f64 },
    Sidechaincompress { threshold_db: f64, ratio: f64 },
    AMix { inputs: u32, duration: String, weights: Vec<f64> },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FadeType { In, Out }

pub type StreamLabel = String;  // e.g., "[0:v]", "[v_out]"
```

**Step 2: `docs/src/render-pipeline.md`** — populate "Render Graph" section with node/edge model + diagram (ASCII or mermaid)

**Step N-1: Verify**
```bash
cargo build -p filmkit-ffmpeg
cargo clippy -p filmkit-ffmpeg -- -D warnings
```

**Step N: Commit**
```bash
git add crates/filmkit-ffmpeg/src/graph/ docs/src/render-pipeline.md
git commit -m "task-10: Render Graph types (nodes, edges, ops)"
```

---

### Task 11: IR → Graph compiler

**Inputs:** task-10 complete
**Outputs:**
- `crates/filmkit-ffmpeg/src/compile/mod.rs`
- `crates/filmkit-ffmpeg/src/compile/video.rs`
- `crates/filmkit-ffmpeg/src/compile/audio.rs`
- `crates/filmkit-ffmpeg/src/compile/mask.rs`
- `crates/filmkit-ffmpeg/src/compile/emit.rs`
- `crates/filmkit-ffmpeg/src/lib.rs` (modified — re-export)

**Docs to update:** `docs/src/render-pipeline.md`

**Step 1: Compiler entry point**

```rust
pub fn compile(ir: &FlatProject) -> Result<RenderGraph> {
    let mut builder = GraphBuilder::new(ir);
    builder.emit_base_canvas();
    for track in &ir.tracks {
        match track.kind {
            TrackKind::Video => builder.emit_video_track(track)?,
            TrackKind::Audio => builder.emit_audio_track(track)?,
        }
    }
    builder.finalize()
}
```

**Step 2: Per-layer emission** — each layer type has a dedicated function in `video.rs` or `audio.rs`:

- `emit_clip_layer`: input → trim → scale → (mask via alphamerge) → (zoompan for ken burns) → transform (pad/overlay base) → output
- `emit_text_layer`: drawtext on base with `enable='between(t,in,out)'`
- `emit_subtitles_layer`: subtitles filter with fontsdir + force_style passthrough
- `emit_color_layer`: color source + overlay with opacity
- `emit_audio_layer`: atrim → volume → afade → (sidechaincompress for duck) → amix

**Step 3: Mask compilation — `mask.rs`**

Oval: uses `geq` filter to generate alpha:
```
geq='if(lte((pow((X-W/2)/(W/2),2)+pow((Y-H/2)/(H/2),2)),1),255,0)'
```
Feather via gaussian blur on the alpha plane.

Rect with rounded corners: `geq` with SDF.

**Step 4: `emit.rs` — Graph → filter_complex string**

```rust
pub fn emit_filter_complex(graph: &RenderGraph) -> String {
    let mut parts = Vec::new();
    for node in &graph.nodes {
        parts.push(emit_node(node));
    }
    parts.join(";\n")
}

fn emit_node(node: &Node) -> String {
    match &node.op {
        Op::Scale { width, height } => format!("{}scale={}:{}{}", inputs(node), width, height, outputs(node)),
        Op::Overlay { x, y } => format!("{}overlay=x={}:y={}{}", inputs(node), x, y, outputs(node)),
        // ... one arm per Op variant ...
    }
}
```

**Step 5: Text escape helper** — sanitize drawtext text field per FFmpeg escape rules (`:`, `\`, `'`, `,`, `%` get backslash-escaped)

**Step N-1: Verify**
```bash
cargo build -p filmkit-ffmpeg
cargo clippy -p filmkit-ffmpeg -- -D warnings
```

**Step N: Commit**
```bash
git add crates/filmkit-ffmpeg/src/compile/ crates/filmkit-ffmpeg/src/lib.rs docs/src/render-pipeline.md
git commit -m "task-11: IR → Render Graph compiler + filter_complex emit"
```

---

### Task 12: Compiler snapshot tests (L2)

**Inputs:** task-11 complete
**Outputs:**
- `crates/filmkit-ffmpeg/src/compile/tests.rs`
- `crates/filmkit-ffmpeg/tests/snapshots/` (new .snap files)
- `crates/filmkit-ffmpeg/tests/fixtures/graphs/` (JSON of FlatProject inputs)

**Docs to update:** none (tests are code)

**Step 1: Fixtures** — IR inputs saved as JSON (serde for FlatProject is Debug-only; use Debug format in snap files directly)

Cases to cover:
- Single color layer (baseline)
- Single clip (no mask, no motion)
- Clip with oval mask
- Clip with Ken Burns motion
- Clip with fade in transition
- Two clips with crossfade
- Text layer persistent
- Subtitles layer
- Audio layer without duck
- Audio with duck (sidechaincompress)
- Full LFC composite (exercises all above)

**Step 2: Snapshot test pattern**

```rust
#[test]
fn compile_lfc_short_filter_complex() {
    let ir = load_ir("lfc-short.json");
    let graph = compile(&ir).unwrap();
    let filter_complex = emit_filter_complex(&graph);
    insta::assert_snapshot!(filter_complex);
}
```

**Step 3: Adversarial text escape test**

```rust
#[test]
fn drawtext_escapes_special_chars() {
    let text = r"Jesus said: "I'm the way, 100%\n of it".";
    let escaped = escape_drawtext(text);
    assert!(!escaped.contains(r"%\n"));  // verify escape
    assert!(!escaped.contains("'"));
}
```

**Step N-1: Verify**
```bash
cargo test -p filmkit-ffmpeg
cargo insta review  # approve new snapshots
```

**Step N: Commit**
```bash
git add crates/filmkit-ffmpeg/src/compile/tests.rs crates/filmkit-ffmpeg/tests/fixtures/ crates/filmkit-ffmpeg/src/snapshots/
git commit -m "task-12: compiler snapshot tests + escape adversarials"
```

---

### Task 13: FFmpeg subprocess executor

**Inputs:** task-12 complete
**Outputs:**
- `crates/filmkit-ffmpeg/src/exec/mod.rs`
- `crates/filmkit-ffmpeg/src/exec/runner.rs`
- `crates/filmkit-ffmpeg/src/exec/progress.rs`
- `crates/filmkit-ffmpeg/src/exec/events.rs`

**Docs to update:** `docs/src/render-pipeline.md` (add "Execution" section)

**Step 1: Runner**

```rust
pub async fn run_render(graph: &RenderGraph, output: &Path, on_event: impl Fn(Event)) -> Result<RenderResult> {
    let filter_complex = emit_filter_complex(graph);
    let mut cmd = Command::new(ffmpeg_binary());
    cmd.env_remove("GROQ_API_KEY");
    cmd.arg("-y")
        .arg("-nostdin")
        .arg("-hide_banner");
    for input in &graph.inputs {
        if let Some(start) = input.src_in { cmd.args(["-ss", &start.to_string()]); }
        if let Some(end) = input.src_out { cmd.args(["-to", &end.to_string()]); }
        cmd.args(["-i", input.path.to_str().unwrap()]);
    }
    cmd.args(["-filter_complex", &filter_complex]);
    cmd.args(["-map", &format!("[{}]", graph.output_video)]);
    cmd.args(["-map", &format!("[{}]", graph.output_audio)]);
    cmd.args(["-c:v", "libx264", "-crf", "18", "-preset", "slow", "-pix_fmt", "yuv420p"]);
    cmd.args(["-c:a", "aac", "-b:a", "192k"]);
    cmd.args(["-movflags", "+faststart"]);
    cmd.arg(output);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = cmd.spawn()?;
    // stderr parsing emits progress events
    parse_progress(&mut child, on_event).await?;
    let status = child.wait().await?;
    if !status.success() {
        return Err(Error::FfmpegEncodeFailed { exit: status.code(), output: /* captured */ });
    }
    Ok(RenderResult { /* stat output file */ })
}
```

**Step 2: Progress parser** — reads stderr line-by-line, matches `frame=N fps=F time=HH:MM:SS.ms`, computes pct based on duration

**Step 3: FFmpeg binary resolution**

```rust
pub fn ffmpeg_binary() -> PathBuf {
    if let Ok(p) = std::env::var("FILMKIT_FFMPEG") { return PathBuf::from(p); }
    which::which("ffmpeg").unwrap_or_else(|_| PathBuf::from("ffmpeg"))
}

pub fn check_ffmpeg_version() -> Result<String> {
    // Run `ffmpeg -version`, parse first line, extract version
    // Compare to min supported (6.0), error if below
}
```

**Step 4: Events** — re-export Event types from Contract 5 (can live in `filmkit-core`, imported here)

**Step N-1: Verify**
```bash
cargo build -p filmkit-ffmpeg
cargo clippy -p filmkit-ffmpeg -- -D warnings
# No tests yet — task 14 adds integration tests
```

**Step N: Commit**
```bash
git add crates/filmkit-ffmpeg/src/exec/ docs/src/render-pipeline.md
git commit -m "task-13: FFmpeg subprocess executor + progress parsing"
```

---

### Task 14: Integration tests (L3) with real FFmpeg fixtures

**Inputs:** task-13 complete
**Outputs:**
- `crates/filmkit-ffmpeg/tests/integration.rs`
- `tests/fixtures/clip-1s.mp4` (1 second, 1080x1920, single color black)
- `tests/fixtures/audio-1s.wav` (1 second, mono, 16kHz, silent)
- `tests/fixtures/audio-1s-music.wav` (1 second, 440Hz sine wave)
- `scripts/gen-fixtures.sh` (regenerates fixtures from scratch)

**Docs to update:** `docs/src/contributing.md` (add Testing section)

**Step 1: `scripts/gen-fixtures.sh`**

```bash
#!/usr/bin/env bash
set -euo pipefail
OUT=${1:-tests/fixtures}
mkdir -p "$OUT"

# 1-second black clip, 1080x1920 @ 30fps
ffmpeg -y -f lavfi -i color=black:s=1080x1920:r=30:d=1 \
  -c:v libx264 -pix_fmt yuv420p -crf 18 "$OUT/clip-1s.mp4"

# 1-second silent audio, mono 16kHz
ffmpeg -y -f lavfi -i anullsrc=r=16000:cl=mono -t 1 "$OUT/audio-1s.wav"

# 1-second 440Hz sine
ffmpeg -y -f lavfi -i sine=frequency=440:sample_rate=16000:duration=1 "$OUT/audio-1s-music.wav"

echo "Fixtures written to $OUT"
```

Run once manually and commit the resulting files.

**Step 2: Integration test**

```rust
// crates/filmkit-ffmpeg/tests/integration.rs
use filmkit_core::schema::*;
use filmkit_core::ir::FlatProject;
use filmkit_ffmpeg::{compile, run_render};
use tempfile::NamedTempFile;

#[tokio::test]
async fn render_minimal_black_canvas() {
    let project: Project = serde_json::from_str(r#"{
        "schema_version": "1.0",
        "name": "test",
        "canvas": {"width": 1080, "height": 1920, "fps": 30, "duration": 1.0, "background": "#000000"},
        "tracks": [{"id": "main", "type": "video", "layers": [
            {"type": "color", "value": "#000000", "in": 0.0, "out": 1.0}
        ]}]
    }"#).unwrap();
    let ir = FlatProject::from_project(project, std::env::current_dir().unwrap()).unwrap();
    let graph = compile(&ir).unwrap();
    let out = NamedTempFile::with_suffix(".mp4").unwrap();
    run_render(&graph, out.path(), |_| {}).await.unwrap();
    // Verify via ffprobe
    let output = std::process::Command::new("ffprobe")
        .args(["-v", "error", "-select_streams", "v:0", "-show_entries", "stream=width,height,duration",
               "-of", "json", out.path().to_str().unwrap()])
        .output().unwrap();
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["streams"][0]["width"], 1080);
    assert_eq!(json["streams"][0]["height"], 1920);
}

// Additional tests: render_clip_with_oval_mask, render_text_overlay, render_audio_layer, render_duck, render_ken_burns
```

**Step 3: `docs/src/contributing.md`** — add "### Testing" section with L1/L2/L3/L4 table + how to run each locally

**Step N-1: Verify**
```bash
bash scripts/gen-fixtures.sh
cargo test -p filmkit-ffmpeg
# Expect: all integration tests pass (requires FFmpeg installed)
```

**Step N: Commit**
```bash
git add crates/filmkit-ffmpeg/tests/ tests/fixtures/*.mp4 tests/fixtures/*.wav scripts/gen-fixtures.sh docs/src/contributing.md
git commit -m "task-14: L3 integration tests with real FFmpeg fixtures"
```

---

### ⏸️ CHECKPOINT — Phase 3 complete

FFmpeg path fully wired. Schema → IR → Graph → filter_complex → FFmpeg subprocess → MP4. Every layer type round-trips end-to-end. No CLI yet.

---

### Phase 4 — CLI surface

### Task 15: clap subcommand scaffold

**Inputs:** task-14 complete
**Outputs:**
- `crates/filmkit/src/cli.rs`
- `crates/filmkit/src/main.rs` (rewritten — dispatches via clap)
- `crates/filmkit/src/output.rs`

**Docs to update:** `docs/src/cli-reference.md`

**Step 1: `cli.rs` — clap derive with all subcommands** (per Contract 8)

```rust
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "filmkit", version, about)]
pub struct Cli {
    #[arg(long, global = true)]
    pub json: bool,
    #[arg(long, short, global = true)]
    pub quiet: bool,
    #[arg(long, short, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Create a new project.json
    New { path: PathBuf, #[arg(long, default_value = "1080x1920")] size: String, /* ... */ },
    /// Render project.json to mp4
    Render { project: PathBuf, #[arg(long)] out: PathBuf, #[arg(long)] dry_run: bool, #[arg(long)] force: bool },
    /// Compile (print filter_complex without rendering)
    Compile { project: PathBuf, #[arg(long)] dry_run: bool },
    /// Add a clip layer to a project
    AddClip { project: PathBuf, src: PathBuf, #[arg(long)] track: Option<String>, /* ... */ },
    AddText { /* ... */ },
    AddAudio { /* ... */ },
    AddSubtitles { /* ... */ },
    Transcribe { /* ... */ },
    Kinetic { /* ... */ },
    Config { /* ... */ },
    Cache { /* ... */ },
}
```

**Step 2: `main.rs` — dispatch**

```rust
use clap::Parser;

fn main() -> miette::Result<()> {
    let cli = filmkit::cli::Cli::parse();
    let rt = tokio::runtime::Runtime::new().map_err(|e| miette::miette!("runtime: {e}"))?;
    rt.block_on(dispatch(cli))
}

async fn dispatch(cli: Cli) -> miette::Result<()> {
    match cli.command {
        Command::Render { .. } => todo!("task-16"),
        _ => unimplemented!("implemented in later task"),
    }
}
```

(Each subcommand panics with `unimplemented!` until its task implements it. This is intentional scaffolding.)

**Step 3: `docs/src/cli-reference.md`** — replace stub with full reference, 1 section per subcommand, between `<!-- CLI-START -->` / `<!-- CLI-END -->` markers for later auto-gen

**Step N-1: Verify**
```bash
cargo build -p filmkit
./target/debug/filmkit --help
# Expect: shows all subcommands
./target/debug/filmkit render --help
# Expect: shows render flags
```

**Step N: Commit**
```bash
git add crates/filmkit/src/cli.rs crates/filmkit/src/main.rs crates/filmkit/src/output.rs docs/src/cli-reference.md
git commit -m "task-15: clap subcommand scaffold"
```

---

### Task 16: Implement `filmkit new` and `filmkit render`

**Inputs:** task-15 complete
**Outputs:**
- `crates/filmkit/src/commands/new.rs`
- `crates/filmkit/src/commands/render.rs`
- `crates/filmkit/src/commands/compile.rs`
- `crates/filmkit/src/commands/mod.rs`
- `crates/filmkit/src/main.rs` (modified — wire dispatch)
- `crates/filmkit/tests/cli.rs` (snapshot test of `--help`)

**Docs to update:** `docs/src/cli-reference.md` (populate New/Render/Compile sections)

**Step 1: `new.rs` — write default project.json**

```rust
pub async fn run(args: NewArgs) -> miette::Result<()> {
    let (w, h) = parse_size(&args.size)?;
    let project = Project {
        schema_version: "1.0".into(),
        name: args.path.file_stem().unwrap().to_string_lossy().into(),
        canvas: Canvas { width: w, height: h, fps: args.fps, duration: args.duration, background: args.bg },
        tracks: vec![],
        assets: Default::default(),
        metadata: Default::default(),
    };
    let json = serde_json::to_string_pretty(&project).into_diagnostic()?;
    std::fs::write(&args.path, json).into_diagnostic()?;
    Ok(())
}
```

**Step 2: `render.rs` — load + validate + IR + compile + execute**

```rust
pub async fn run(args: RenderArgs, output_mode: OutputMode) -> miette::Result<()> {
    let json = std::fs::read_to_string(&args.project).into_diagnostic()?;
    let project: Project = serde_json::from_str(&json).into_diagnostic()?;
    validate_project(&project).into_diagnostic()?;
    let project_root = args.project.parent().unwrap().canonicalize().into_diagnostic()?;
    let ir = FlatProject::from_project(project, project_root).into_diagnostic()?;
    let graph = compile(&ir).into_diagnostic()?;

    if args.dry_run {
        println!("{}", emit_filter_complex(&graph));
        return Ok(());
    }

    if args.out.exists() && !args.force {
        return Err(miette::miette!(code = "output_exists", "{} exists; pass --force to overwrite", args.out.display()));
    }

    let output_mode_clone = output_mode.clone();
    run_render(&graph, &args.out, move |ev| output_mode_clone.emit(ev)).await.into_diagnostic()?;
    Ok(())
}
```

**Step 3: `compile.rs` — same as render but stops after emit**

**Step 4: `commands/mod.rs`** — re-export + wire dispatch in `main.rs`

**Step 5: Snapshot test of `--help`**

```rust
// crates/filmkit/tests/cli.rs
#[test]
fn help_output_stable() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_filmkit"))
        .arg("--help").output().unwrap();
    insta::assert_snapshot!(String::from_utf8_lossy(&output.stdout));
}
```

**Step N-1: Verify**
```bash
# Integration test: new + render full path
cd /tmp && rm -rf filmkit-smoke && mkdir filmkit-smoke && cd filmkit-smoke
$OLDPWD/target/debug/filmkit new test.json
$OLDPWD/target/debug/filmkit render test.json --out test.mp4
# Expect: mp4 created (empty canvas fine)
ffprobe test.mp4  # should show 1080x1920, duration matches project
```

**Step N: Commit**
```bash
git add crates/filmkit/src/commands/ crates/filmkit/src/main.rs crates/filmkit/tests/cli.rs docs/src/cli-reference.md
git commit -m "task-16: implement filmkit new / render / compile"
```

---

### Task 17: Implement mutation subcommands (add-clip, add-text, add-audio, add-subtitles)

**Inputs:** task-16 complete
**Outputs:**
- `crates/filmkit/src/commands/add_clip.rs`
- `crates/filmkit/src/commands/add_text.rs`
- `crates/filmkit/src/commands/add_audio.rs`
- `crates/filmkit/src/commands/add_subtitles.rs`
- `crates/filmkit/src/commands/project_io.rs` (helper: load → mutate → save with backup)

**Docs to update:** `docs/src/cli-reference.md`

**Step 1: `project_io.rs`**

```rust
pub fn load(path: &Path) -> Result<Project> {
    let json = std::fs::read_to_string(path)?;
    let project = serde_json::from_str(&json)?;
    Ok(project)
}

pub fn save(path: &Path, project: &Project) -> Result<()> {
    // Write atomically: tmp file then rename
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(project)?;
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

pub fn get_or_create_track(project: &mut Project, id: &str, kind: TrackKind) -> &mut Track {
    if let Some(idx) = project.tracks.iter().position(|t| t.id == id) {
        return &mut project.tracks[idx];
    }
    project.tracks.push(Track { id: id.into(), kind, layers: vec![] });
    project.tracks.last_mut().unwrap()
}
```

**Step 2: Each `add_*.rs` — load, build Layer, append to track, save**

```rust
// add_clip.rs
pub fn run(args: AddClipArgs) -> miette::Result<()> {
    let mut project = project_io::load(&args.project).into_diagnostic()?;
    let layer = Layer::Clip(ClipLayer {
        id: args.id,
        src: args.src,
        in_time: args.in_time.unwrap_or(next_in_time(&project, &args.track.as_deref().unwrap_or("main"))),
        out: args.out,
        src_in: args.src_in,
        src_out: args.src_out,
        transform: Transform {
            x: args.x.unwrap_or(0.0),
            y: args.y.unwrap_or(0.0),
            scale: args.scale.unwrap_or(1.0),
            opacity: 1.0,
            rotation: 0.0,
        },
        mask: args.mask.map(|m| parse_mask(&m)).transpose()?,
        motion: if args.ken_burns { Some(default_ken_burns()) } else { None },
        in_transition: None,
        out_transition: None,
    });
    let track = project_io::get_or_create_track(&mut project, args.track.as_deref().unwrap_or("main"), TrackKind::Video);
    track.layers.push(layer);
    project_io::save(&args.project, &project).into_diagnostic()?;
    Ok(())
}
```

**Step 3: Tests** — smoke test via tempfile: new + add_clip + verify JSON contains layer

**Step N-1: Verify**
```bash
cd /tmp && rm -rf filmkit-smoke2 && mkdir filmkit-smoke2 && cd filmkit-smoke2
cp $OLDPWD/tests/fixtures/clip-1s.mp4 .
$OLDPWD/target/debug/filmkit new p.json --duration 1
$OLDPWD/target/debug/filmkit add-clip p.json clip-1s.mp4 --in 0 --out 1
$OLDPWD/target/debug/filmkit render p.json --out out.mp4
# Expect: mp4 created
```

**Step N: Commit**
```bash
git add crates/filmkit/src/commands/ docs/src/cli-reference.md
git commit -m "task-17: add-clip / add-text / add-audio / add-subtitles"
```

---

### Task 18: TTY vs JSON output mode + miette errors

**Inputs:** task-17 complete
**Outputs:**
- `crates/filmkit/src/output.rs` (rewrite — OutputMode enum)
- `crates/filmkit/src/errors.rs` (miette::Diagnostic mapping from filmkit-core::Error)

**Docs to update:** `docs/src/errors.md`, `docs/src/cli-reference.md`

**Step 1: `output.rs`**

```rust
#[derive(Debug, Clone)]
pub enum OutputMode {
    Tty { progress: Arc<indicatif::MultiProgress> },
    Json,
    Quiet,
}

impl OutputMode {
    pub fn detect(json_flag: bool, quiet: bool) -> Self {
        if quiet { return Self::Quiet; }
        if json_flag || !std::io::stdout().is_terminal() { return Self::Json; }
        Self::Tty { progress: Arc::new(indicatif::MultiProgress::new()) }
    }
    pub fn emit(&self, event: Event) { /* match + dispatch */ }
}
```

**Step 2: `errors.rs` — map filmkit-core errors to miette diagnostic**

```rust
impl From<filmkit_core::errors::Error> for miette::Error {
    fn from(e: filmkit_core::errors::Error) -> Self {
        let code = e.code();
        let hint = hint_for(code);
        miette::miette!(code = code, help = hint, "{}", e)
    }
}

fn hint_for(code: &str) -> Option<String> {
    match code {
        "missing_asset" => Some("check the path and that the file exists".into()),
        "ffmpeg_not_found" => Some("install ffmpeg: brew install ffmpeg / apt install ffmpeg".into()),
        "ffmpeg_version_too_old" => Some("filmkit requires FFmpeg ≥ 6.0".into()),
        "groq_auth_failed" => Some("set GROQ_API_KEY or run: filmkit config set groq.api_key <key>".into()),
        _ => None,
    }
}
```

**Step 3: Exit code mapping** — `main.rs` catches miette error, inspects `code`, maps to exit code per Contract 7

**Step N-1: Verify**
```bash
# Test JSON mode
./target/debug/filmkit --json render nonexistent.json --out x.mp4 2>&1 | head -1
# Expect: NDJSON error event with code="schema_invalid" or similar

# Test TTY mode (interactive)
./target/debug/filmkit render tests/fixtures/... --out /tmp/out.mp4
# Expect: progress bar
```

**Step N: Commit**
```bash
git add crates/filmkit/src/output.rs crates/filmkit/src/errors.rs crates/filmkit/src/main.rs docs/src/errors.md docs/src/cli-reference.md
git commit -m "task-18: TTY/JSON output auto-detect + miette error mapping"
```

---

### ⏸️ CHECKPOINT — Phase 4 complete

Full CLI: `new`, `render`, `compile`, `add-clip`, `add-text`, `add-audio`, `add-subtitles`, TTY+JSON output, miette errors, stable exit codes. LFC-style short still requires captions (Phase 5).

---

### Phase 5 — AI + captions

### Task 19: Groq Whisper client (`filmkit-ai`)

**Inputs:** task-18 complete
**Outputs:**
- `crates/filmkit-ai/src/groq.rs`
- `crates/filmkit-ai/src/lib.rs` (modified — export groq)
- `crates/filmkit-ai/src/errors.rs`

**Docs to update:** `docs/src/kinetic-captions.md`

**Step 1: Groq client**

```rust
pub struct GroqClient {
    api_key: String,
    client: reqwest::Client,
}

impl GroqClient {
    pub fn from_env() -> Result<Self> {
        let key = std::env::var("GROQ_API_KEY").map_err(|_| Error::GroqAuthFailed)?;
        Ok(Self { api_key: key, client: reqwest::Client::new() })
    }

    pub async fn transcribe(&self, audio_path: &Path, language: Option<&str>) -> Result<WordsFile> {
        let file_body = tokio::fs::read(audio_path).await?;
        let filename = audio_path.file_name().unwrap().to_string_lossy().into_owned();

        let mut form = reqwest::multipart::Form::new()
            .text("model", "whisper-large-v3-turbo")
            .text("response_format", "verbose_json")
            .text("timestamp_granularities[]", "word")
            .text("timestamp_granularities[]", "segment")
            .part("file", reqwest::multipart::Part::bytes(file_body).file_name(filename));
        if let Some(lang) = language {
            form = form.text("language", lang.to_string());
        }

        let resp = self.client.post("https://api.groq.com/openai/v1/audio/transcriptions")
            .bearer_auth(&self.api_key)
            .multipart(form)
            .send().await?;

        match resp.status().as_u16() {
            200 => {}
            401 => return Err(Error::GroqAuthFailed),
            429 => return Err(Error::GroqRateLimit),
            500..=599 => return Err(Error::GroqServerError),
            _ => return Err(Error::GroqServerError),
        }

        let raw: serde_json::Value = resp.json().await?;
        // Transform Groq response to WordsFile schema (Contract 2)
        Ok(groq_response_to_words_file(raw, audio_path)?)
    }
}
```

**Step 2: `errors.rs`** — GroqAuthFailed, GroqRateLimit, GroqServerError, GroqTimeout (with codes per Contract 6)

**Step 3: Custom Debug impl on GroqClient** — redacts `api_key` to `***REDACTED***`

**Step 4: `docs/src/kinetic-captions.md`** — populate "Transcription" section with flow diagram + API call details

**Step N-1: Verify**
```bash
cargo build -p filmkit-ai
# No network test here (needs key); integration test in task 20
```

**Step N: Commit**
```bash
git add crates/filmkit-ai/src/ docs/src/kinetic-captions.md
git commit -m "task-19: Groq Whisper client with word-level timestamps"
```

---

### Task 20: `filmkit transcribe` CLI command

**Inputs:** task-19 complete
**Outputs:**
- `crates/filmkit/src/commands/transcribe.rs`
- `crates/filmkit/src/commands/mod.rs` (modified)
- `crates/filmkit/tests/transcribe_integration.rs` (gated behind `--ignored` or `GROQ_API_KEY` env)

**Docs to update:** `docs/src/cli-reference.md`, `docs/src/kinetic-captions.md`

**Step 1: Command**

```rust
pub async fn run(args: TranscribeArgs) -> miette::Result<()> {
    let client = GroqClient::from_env().into_diagnostic()?;
    let words = client.transcribe(&args.audio, args.language.as_deref()).await.into_diagnostic()?;
    let json = serde_json::to_string_pretty(&words).into_diagnostic()?;
    std::fs::write(&args.out, json).into_diagnostic()?;
    Ok(())
}
```

**Step 2: Integration test — `#[ignore]` unless env set**

```rust
#[tokio::test]
#[ignore = "requires GROQ_API_KEY"]
async fn transcribe_real_audio() {
    if std::env::var("GROQ_API_KEY").is_err() { return; }
    // Use 1-second sine wave fixture
    let out = NamedTempFile::with_suffix(".json").unwrap();
    // Run binary with `transcribe`
    // Assert valid WordsFile JSON output
}
```

**Step 3: Docs** — add CLI example with real audio file

**Step N-1: Verify**
```bash
# Local smoke test (requires GROQ_API_KEY set)
export GROQ_API_KEY=gsk_...
./target/debug/filmkit transcribe tests/fixtures/audio-1s-music.wav --out /tmp/words.json
# Expect: valid words.json with at least `schema_version`, `words`, `segments`
```

**Step N: Commit**
```bash
git add crates/filmkit/src/commands/transcribe.rs crates/filmkit/tests/transcribe_integration.rs docs/src/cli-reference.md docs/src/kinetic-captions.md
git commit -m "task-20: filmkit transcribe CLI command"
```

---

### Task 21: Kinetic ASS builder + presets

**Inputs:** task-20 complete
**Outputs:**
- `crates/filmkit-core/src/kinetic/mod.rs`
- `crates/filmkit-core/src/kinetic/preset.rs`
- `crates/filmkit-core/src/kinetic/builder.rs`
- `crates/filmkit-core/src/kinetic/chunker.rs`
- `crates/filmkit-core/src/kinetic/presets/lfc.toml`
- `crates/filmkit-core/src/kinetic/presets/tiktok.toml`
- `crates/filmkit-core/src/kinetic/presets/minimal.toml`
- `crates/filmkit-core/src/kinetic/tests.rs`

**Docs to update:** `docs/src/kinetic-captions.md`

**Step 1: Preset TOML files** — copy content from Contract 4 (LFC) + equivalents for tiktok + minimal

**Step 2: `preset.rs` — load preset**

```rust
const LFC: &str = include_str!("presets/lfc.toml");
const TIKTOK: &str = include_str!("presets/tiktok.toml");
const MINIMAL: &str = include_str!("presets/minimal.toml");

pub fn load_preset(name: &str) -> Result<KineticPreset> {
    let src = match name {
        "lfc" => LFC,
        "tiktok" => TIKTOK,
        "minimal" => MINIMAL,
        _ => return Err(Error::KineticPresetUnknown { name: name.into() }),
    };
    Ok(toml::from_str(src)?)
}

pub fn load_preset_file(path: &Path) -> Result<KineticPreset> {
    let src = std::fs::read_to_string(path)?;
    Ok(toml::from_str(&src)?)
}
```

**Step 3: `chunker.rs` — group words into caption lines**

```rust
pub fn chunk_words(words: &[Word], preset: &KineticPreset) -> Vec<Chunk> {
    // Group words into chunks respecting:
    //   - preset.layout.max_words_per_line
    //   - preset.layout.max_chars_per_line
    //   - preset.layout.max_chunk_duration_s
    //   - preset.layout.break_on_sentence (if word ends with .!?)
    // Return Vec<Chunk> where each Chunk has start/end + words
}
```

**Step 4: `builder.rs` — emit ASS file**

```rust
pub fn build_ass(
    words: &[Word],
    highlights: &HighlightsFile,
    preset: &KineticPreset,
    canvas_width: u32,
    canvas_height: u32,
) -> String {
    // 1. Header: [Script Info] + [V4+ Styles] from preset
    // 2. For each chunk:
    //    For each word in chunk:
    //      Emit a Dialogue event at word.start..word.end
    //      With override tags: color (default or from highlights), scale (current_word.scale)
    // Returns full ASS text
}
```

**Step 5: Highlight matcher** — case-insensitive, whole-word match (normalize: lowercase, strip punctuation)

```rust
pub fn highlight_color_for(word: &str, highlights: &HighlightsFile, preset: &KineticPreset) -> Option<&String> {
    let normalized = normalize(word);
    for (color_name, words) in &highlights.highlights {
        if words.iter().any(|w| normalize(w) == normalized) {
            return preset.colors.get(color_name);
        }
    }
    None
}
```

**Step 6: Tests**

- Unit: chunker groups 4-word chunks at sentence boundaries
- Unit: highlight matcher is case-insensitive
- Snapshot: full ASS output for LFC preset + fixture words + fixture highlights

**Step 7: Docs** — kinetic-captions.md full spec

**Step N-1: Verify**
```bash
cargo test -p filmkit-core
```

**Step N: Commit**
```bash
git add crates/filmkit-core/src/kinetic/ docs/src/kinetic-captions.md
git commit -m "task-21: kinetic ASS builder + LFC/tiktok/minimal presets"
```

---

### Task 22: `filmkit kinetic` CLI + `--from-markdown`

**Inputs:** task-21 complete
**Outputs:**
- `crates/filmkit/src/commands/kinetic.rs`
- `crates/filmkit/src/commands/markdown_extract.rs` (parse `**word**` → highlights)
- `crates/filmkit/src/commands/mod.rs` (modified)

**Docs to update:** `docs/src/cli-reference.md`, `docs/src/kinetic-captions.md`

**Step 1: `kinetic.rs`**

```rust
pub fn run(args: KineticArgs) -> miette::Result<()> {
    let preset = if let Some(path) = &args.style_file {
        load_preset_file(path).into_diagnostic()?
    } else {
        load_preset(&args.style).into_diagnostic()?
    };

    let (words_path, highlights) = if let Some(md_path) = &args.from_markdown {
        let (words, highlights) = extract_from_markdown(md_path, args.audio.as_ref().unwrap())?;
        // markdown_extract calls transcribe internally, then extracts **bold** words
        (words, highlights)
    } else {
        let words: WordsFile = serde_json::from_str(&std::fs::read_to_string(args.words.as_ref().unwrap()).into_diagnostic()?).into_diagnostic()?;
        let highlights: HighlightsFile = serde_json::from_str(&std::fs::read_to_string(args.highlights.as_ref().unwrap()).into_diagnostic()?).into_diagnostic()?;
        (words, highlights)
    };

    let ass = build_ass(&words_path.words, &highlights, &preset, 1080, 1920);
    std::fs::write(&args.out, ass).into_diagnostic()?;
    Ok(())
}
```

**Step 2: `markdown_extract.rs`**

```rust
pub fn extract_highlights(markdown: &str) -> HighlightsFile {
    // Parse markdown, collect **word** or **phrase** tokens
    // Add to highlights.yellow (default color for markdown emphasis)
    let re = regex::Regex::new(r"\*\*([^*]+)\*\*").unwrap();
    let mut yellow: Vec<String> = vec![];
    for cap in re.captures_iter(markdown) {
        yellow.push(cap[1].to_string());
    }
    HighlightsFile {
        schema_version: "1.0".into(),
        highlights: HashMap::from([("yellow".into(), yellow)]),
        phrases: HashMap::new(),
    }
}
```

**Step 3: Tests** — `**fogueira**` in markdown → yellow highlight

**Step N-1: Verify**
```bash
# Smoke test full pipeline end-to-end:
./target/debug/filmkit transcribe audio.mp3 --out words.json
echo '{"schema_version":"1.0","highlights":{"yellow":["fogueira"]}}' > highlights.json
./target/debug/filmkit kinetic words.json highlights.json --style lfc --out caps.ass
# Expect: valid ASS with [Script Info], [V4+ Styles], Dialogue events
```

**Step N: Commit**
```bash
git add crates/filmkit/src/commands/kinetic.rs crates/filmkit/src/commands/markdown_extract.rs docs/src/cli-reference.md docs/src/kinetic-captions.md
git commit -m "task-22: filmkit kinetic CLI + markdown emphasis extraction"
```

---

### ⏸️ CHECKPOINT — Phase 5 complete

AI + captions wired. Full pipeline exists end-to-end: `transcribe` + `kinetic` + `new`/`add-*`/`render`. LFC short reproducible manually via CLI chain.

---

### Phase 6 — LFC template + MVP acceptance

### Task 23: LFC template + template docs

**Inputs:** task-22 complete
**Outputs:**
- `templates/lfc-short.json` (canonical template at repo root)
- `crates/filmkit/src/commands/render.rs` (modified — support `--template` + `--slots`)
- `crates/filmkit-core/src/template/resolve.rs` (new — loads named template from templates/ or path)

**Docs to update:** `docs/src/templates.md` (full LFC worked example)

**Step 1: `templates/lfc-short.json`** — production-ready template. Same structure as fixture in task 09 but polished:

```json
{
  "schema_version": "1.0",
  "name": "$slot.name",
  "canvas": {"width": 1080, "height": 1920, "fps": 30, "duration": "$slot.duration", "background": "#000000"},
  "tracks": [
    {"id": "video", "type": "video", "layers": [
      {"$for_each": "$slot.clips", "as": "c", "template": {
        "type": "clip",
        "src": "$c.src",
        "in": "$c.in",
        "out": "$c.out",
        "transform": {"x": 0, "y": 600, "scale": 1.0, "opacity": 1.0, "rotation": 0},
        "mask": {"type": "oval", "width": 900, "height": 1100, "feather": 8},
        "motion": {"type": "ken_burns", "zoom_from": 1.0, "zoom_to": 1.12, "pan": [0, 0, 0, -40]}
      }}
    ]},
    {"id": "overlay", "type": "video", "layers": [
      {"type": "text", "value": "$slot.hook_text", "in": 0.0, "out": "$slot.duration",
       "style": {"font": "Playfair Display Bold", "size": 52, "color": "#FFFFFF",
                 "stroke": {"width": 2, "color": "#000000"},
                 "align": "center", "position": "top", "margin_y": 120}}
    ]},
    {"id": "captions", "type": "video", "layers": [
      {"type": "subtitles", "src": "$slot.ass_file", "in": 0.0, "out": "$slot.duration"}
    ]},
    {"id": "voice", "type": "audio", "layers": [
      {"type": "audio", "src": "$slot.narration", "in": 0.0, "out": "$slot.duration", "volume_db": 0}
    ]},
    {"id": "music", "type": "audio", "layers": [
      {"type": "audio", "src": "$slot.trilha", "in": 0.0, "out": "$slot.duration", "volume_db": -18,
       "duck": {"sidechain": "voice", "threshold_db": -20, "ratio": 4.0}}
    ]}
  ]
}
```

**Step 2: `render.rs` flags**

```rust
#[derive(Args)]
pub struct RenderArgs {
    pub project: Option<PathBuf>,
    #[arg(long, conflicts_with = "project")]
    pub template: Option<String>,
    #[arg(long, requires = "template")]
    pub slots: Option<PathBuf>,
    #[arg(long)]
    pub out: PathBuf,
    #[arg(long)]
    pub dry_run: bool,
    #[arg(long)]
    pub force: bool,
}
```

**Step 3: `resolve.rs`** — named template resolution

```rust
pub fn resolve_template(name: &str) -> Result<PathBuf> {
    // 1. Check TEMPLATES_DIR env var
    // 2. Check ./templates/
    // 3. Check ~/.config/filmkit/templates/
    // 4. Check built-in (embedded via include_str!)
    // Return path OR error with `template_not_found` code
}
```

**Step 4: Render command dispatches** — if template+slots, expand first; else load project directly

**Step 5: Docs** — docs/src/templates.md "Worked Example: Learn From Christ" with complete slots.json for francisco-sultan short

**Step N-1: Verify**
```bash
# Setup: stage lfc assets
cd /tmp/lfc-smoke && ln -s /Users/lfari/Projects/lucas-notes/tasks/active/051-christ-shorts-playbook/projects/francisco-sultan/{clips,audio} .
# Create slots.json (hand-authored from fixture)
./target/debug/filmkit render --template lfc-short --slots slots.json --out final.mp4
# Expect: mp4 rendered successfully (not pixel-identical to 0415.mp4, but same structure)
```

**Step N: Commit**
```bash
git add templates/lfc-short.json crates/filmkit/src/commands/render.rs crates/filmkit-core/src/template/resolve.rs docs/src/templates.md
git commit -m "task-23: LFC template + render --template/--slots flags"
```

---

### Task 24: Test fixture 1 — minimal short

**Inputs:** task-23 complete
**Outputs:**
- `tests/fixtures/mvp/minimal/project.json`
- `tests/fixtures/mvp/minimal/clip.mp4` (1s, 1080x1920, solid blue)
- `tests/fixtures/mvp/minimal/audio.mp3` (1s, sine wave)
- `tests/fixtures/mvp/minimal/captions.ass` (hand-authored tiny kinetic caption)
- `tests/mvp_minimal.rs` (integration test)

**Docs to update:** none (fixtures are code-adjacent)

**Step 1: Generate fixture assets** via extended `scripts/gen-fixtures.sh`

```bash
# Append to gen-fixtures.sh:
ffmpeg -y -f lavfi -i color=c=0x1a3a7e:s=1080x1920:r=30:d=1 -c:v libx264 -pix_fmt yuv420p -crf 18 tests/fixtures/mvp/minimal/clip.mp4
ffmpeg -y -f lavfi -i sine=frequency=440:sample_rate=44100:duration=1 tests/fixtures/mvp/minimal/audio.mp3
```

**Step 2: `project.json`** — minimal valid short with 1 clip + 1 audio

**Step 3: Hand-author `captions.ass`** — basic karaoke line

**Step 4: Integration test**

```rust
#[tokio::test]
async fn mvp_minimal_renders() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("out.mp4");
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_filmkit"))
        .args(["render", "tests/fixtures/mvp/minimal/project.json", "--out"])
        .arg(&out)
        .status().unwrap();
    assert!(status.success());
    // ffprobe sanity: 1080x1920, 1 second duration
}
```

**Step N-1: Verify**
```bash
cargo test --test mvp_minimal
```

**Step N: Commit**
```bash
git add tests/fixtures/mvp/minimal/ tests/mvp_minimal.rs scripts/gen-fixtures.sh
git commit -m "task-24: MVP test fixture 1 (minimal short)"
```

---

### Task 25: Test fixture 2 — LFC complete + golden + SSIM regression

**Inputs:** task-24 complete
**Outputs:**
- `tests/fixtures/mvp/lfc/project.json` (expanded from LFC template with real clips)
- `tests/fixtures/mvp/lfc/clips/*.mp4` (borrowed from francisco-sultan project — copy the 7 clips; total ~45MB; commit via Git LFS setup in this task)
- `tests/fixtures/mvp/lfc/audio/narr.mp3`
- `tests/fixtures/mvp/lfc/audio/trilha.mp3`
- `tests/fixtures/mvp/lfc/captions.ass` (generated via `filmkit kinetic`)
- `tests/golden/lfc.mp4` (golden reference render)
- `tests/mvp_lfc.rs` (L4 SSIM regression test, feature-gated)
- `.gitattributes` (LFS for .mp4 and .mp3 in tests/fixtures/mvp/ and tests/golden/)

**Docs to update:** `docs/src/contributing.md` (add Git LFS setup)

**Step 1: Git LFS** — `.gitattributes`:
```
tests/fixtures/mvp/**/*.mp4 filter=lfs diff=lfs merge=lfs -text
tests/fixtures/mvp/**/*.mp3 filter=lfs diff=lfs merge=lfs -text
tests/golden/*.mp4 filter=lfs diff=lfs merge=lfs -text
```
Run `git lfs install` locally before committing.

**Step 2: Copy francisco-sultan assets**

```bash
mkdir -p tests/fixtures/mvp/lfc/{clips,audio}
cp /Users/lfari/Projects/lucas-notes/tasks/active/051-christ-shorts-playbook/projects/francisco-sultan/clips/*.mp4 tests/fixtures/mvp/lfc/clips/
cp /Users/lfari/Projects/lucas-notes/tasks/active/051-christ-shorts-playbook/projects/francisco-sultan/audio/narr-01.mp3 tests/fixtures/mvp/lfc/audio/narr.mp3
cp /Users/lfari/Projects/lucas-notes/tasks/active/051-christ-shorts-playbook/projects/francisco-sultan/audio/trilha.mp3 tests/fixtures/mvp/lfc/audio/trilha.mp3
```

**Step 3: Generate captions via CLI**

```bash
./target/debug/filmkit transcribe tests/fixtures/mvp/lfc/audio/narr.mp3 --out /tmp/words.json
# Hand-author highlights.json with LFC-appropriate keywords
./target/debug/filmkit kinetic /tmp/words.json highlights.json --style lfc --out tests/fixtures/mvp/lfc/captions.ass
```

**Step 4: Hand-author `slots.json`** + expand template + save as `project.json`

```bash
./target/debug/filmkit render --template lfc-short --slots slots.json --out tests/golden/lfc.mp4
```

This is the **golden** — visually verified by human (Lucas) that it matches LFC style.

**Step 5: Extract `project.json`** — can be done via `filmkit expand --template lfc-short --slots slots.json --out project.json` (add this as convenience subcommand OR hand-author)

**Step 6: L4 SSIM test**

```rust
// tests/mvp_lfc.rs
#![cfg(feature = "visual")]

#[tokio::test]
async fn mvp_lfc_matches_golden() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("out.mp4");
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_filmkit"))
        .args(["render", "tests/fixtures/mvp/lfc/project.json", "--out"])
        .arg(&out)
        .status().unwrap();
    assert!(status.success());

    // Extract N frames from out and golden via ffmpeg
    // Compute SSIM per frame via `image` crate
    // Assert mean SSIM >= 0.95
    let ssim = compare_videos_ssim(&out, "tests/golden/lfc.mp4", 10);
    assert!(ssim >= 0.95, "mean SSIM {} < 0.95", ssim);
}
```

**Step 7: Add feature flag** — `[features] visual = []` in `Cargo.toml`

**Step 8: Add nightly CI workflow `visual.yml`**

```yaml
name: Visual Regression
on:
  schedule: [{ cron: '0 3 * * *' }]
  workflow_dispatch:
jobs:
  ssim:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with: { lfs: true }
      - uses: dtolnay/rust-toolchain@master
        with: { toolchain: 1.82.0 }
      - uses: Swatinem/rust-cache@v2
      - run: sudo apt-get install -y ffmpeg
      - run: cargo test --features visual -- --ignored
```

**Step N-1: Verify**
```bash
cargo test --features visual
# Expect: SSIM >= 0.95 pass
```

**Step N: Commit**
```bash
git lfs track "tests/fixtures/mvp/**/*.mp4" "tests/fixtures/mvp/**/*.mp3" "tests/golden/*.mp4"
git add .gitattributes tests/fixtures/mvp/lfc/ tests/golden/ tests/mvp_lfc.rs .github/workflows/visual.yml Cargo.toml docs/src/contributing.md
git commit -m "task-25: MVP test fixture 2 (LFC complete) + L4 SSIM golden"
```

---

### Task 26: Test fixture 3 — regression suite + v0.1.0 tag

**Inputs:** task-25 complete
**Outputs:**
- `tests/fixtures/mvp/regression/` (3 edge-case projects)
  - `empty-text.json` — text with empty string (should render, not crash)
  - `long-title.json` — title overflowing canvas width
  - `multi-language.json` — captions in PT-BR + EN concurrently
- `tests/mvp_regression.rs`
- `CHANGELOG.md` (moved Unreleased → 0.1.0)
- `Cargo.toml` (version bump to `0.1.0` — already there; confirm)

**Docs to update:** `docs/src/faq.md` (populate with common issues from task execution)

**Step 1: Regression fixtures** — 3 `project.json` files exercising edge cases

**Step 2: Regression tests**

```rust
#[test]
fn empty_text_renders() { /* ... */ }
#[test]
fn long_title_truncates_or_wraps() { /* ... */ }
#[test]
fn multi_language_ass_works() { /* ... */ }
```

**Step 3: Update CHANGELOG.md**

```markdown
## [0.1.0] — 2026-05-XX

### Added
- Cargo workspace with 4 crates (filmkit, filmkit-core, filmkit-ffmpeg, filmkit-ai)
- `project.json` schema (v1.0) with 5 layer types
- Template system with `$slot` / `$for_each` expansion
- CLI subcommands: new, render, compile, add-clip, add-text, add-audio, add-subtitles, transcribe, kinetic
- LFC template for Learn From Christ style Shorts
- Kinetic caption ASS builder with 3 presets (lfc, tiktok, minimal)
- Markdown emphasis extraction (`--from-markdown`)
- Groq Whisper integration for word-level transcription
- L1/L2/L3 test coverage; L4 SSIM visual regression (feature-gated)
- TTY + JSON output modes, stable error codes, SemVer
```

**Step 4: Populate `docs/src/faq.md`**

Common issues gathered from execution:
- FFmpeg version mismatch
- Groq API key not set
- Font missing (`fc-list` doesn't find requested font)
- Output path conflicts
- Cache directory permissions

Each with problem → hint → fix.

**Step 5: Final verification — full MVP acceptance (Criterion B + C)**

```bash
# Criterion C — all fixtures pass
cargo test                           # L1 + L2 + L3
cargo test --features visual         # L4

# Criterion B — LFC visual sanity
./target/debug/filmkit render --template lfc-short --slots tests/fixtures/mvp/lfc/slots.json --out /tmp/release-candidate.mp4
open /tmp/release-candidate.mp4      # Human inspection: parece LFC? sim/não
```

**Step 6: Tag release**

```bash
git commit -m "task-26: regression fixtures + CHANGELOG v0.1.0"
git tag v0.1.0
git push origin main --tags
# cargo-dist runs release.yml automatically
```

**Step 7: Post-release verification**

- GitHub Release contains 4 target binaries + installer + checksums
- Homebrew tap `lucasgrow/homebrew-filmkit` has updated formula
- `curl -LsSf https://github.com/lucasgrow/film-toolkit/releases/latest/download/filmkit-installer.sh | sh` works
- `filmkit --version` prints `0.1.0`

**Step N: PRD complete.** Update `progress.json` to `index: 26, total: 26`. MVP delivered.

```bash
git commit -m "task-26: MVP v0.1.0 complete"
git push origin main
```

---

### ⏸️ CHECKPOINT — Phase 6 complete

**MVP acceptance achieved (Criterion B + C):**

- ✅ All 3 test fixtures pass (minimal, LFC complete, regression)
- ✅ L4 SSIM ≥ 0.95 vs golden
- ✅ Human visual inspection: rendered output matches LFC style (canvas preto + oval mask + top overlay + kinetic captions + keyword amarelo + narration + ducked trilha)
- ✅ v0.1.0 tagged and released via cargo-dist
- ✅ Homebrew + shell installer live
- ✅ Docs deployed to GitHub Pages

**Next (post-MVP, out of scope):**
- Windows support
- More transitions (Wipe, Slide, Zoom)
- Color grading (LUT, curves)
- Beat detection for auto-sync
- Cloud render backend (fal.ai)
- TUI editor (optional)
