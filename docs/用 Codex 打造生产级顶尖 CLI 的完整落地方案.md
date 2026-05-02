# 用 Codex 打造生产级顶尖 CLI 的完整落地方案

## 结论先行

根据 entity["organization","OpenAI","ai company"] 官方文档，官方现在把你说的“Codex Desktop”称为 **Codex app**：它是一个桌面端代码工作台，核心优势是并行线程、内置 Git worktree、automations 和 Git 工作流；与此同时，Codex CLI 是开源的、并且本身就是用 Rust 构建的。对你的目标来说，**最稳妥、最可持续的路线**不是“把一段超长总提示词直接交给代理一次性生成整个系统”，而是把 Codex app 当成**指挥中枢**，把你的 CLI 本体做成**Rust workspace 的模块化内核**，再把“自动生成、自动导入、自动演化、自我增强”拆成 **AGENTS.md + skills + MCP + subagents + eval loop + CI/release** 六层系统。这样既能保留高度自动化，又能把耦合、风险、漂移和供应链问题压到最低。citeturn10view0turn24view2turn27view0turn15view4turn15view2

如果你的目标是“生产级且业内顶尖”，我给你的明确判断是：**CLI 内核首选 Rust；插件系统首选“Wasm 默认、RPC 兜底”的双层模型；自动演化首选“评测驱动迭代”，而不是“无约束自改核心策略”**。Rust 的 ownership 规则在编译期检查内存管理，Safe Rust 默认避免 dangling pointer、use-after-free 等未定义行为，同时没有运行时垃圾回收开销；Cargo workspace 天然适合把一个大 CLI 拆成多个低耦合 crate 一起演化。对于插件，WebAssembly/Wasmtime/Extism 提供了更强的隔离与跨语言能力，而 subprocess RPC 模型已经在成熟插件架构里验证过“插件崩了不拖垮宿主”的价值。citeturn24view0turn24view1turn24view3turn21view0turn21view1turn21view2turn21view4turn21view5

同时，我不建议你把“完全无人干预”当作最高目标。你给的参考项目 AutoResearchClaw 在较新的版本里已经从“纯 автономy”转向 **human-in-the-loop co-pilot**，并引入干预模式、claim verification、成本护栏和分支探索；Codex 自身也默认把网络访问关掉，并用 sandbox + approval policy 控制行动边界。对真正要上线的 CLI 产品来说，**编码与日常优化可以高度自动化，但 release、签名、权限策略、插件白名单、AGENTS 规则这些“改变边界”的动作必须保留人工 gate**。这不是保守，而是工业化。citeturn9view1turn9view0turn9view6turn9view7turn27view0

## 把提示词变成 Codex 可执行系统

你的原始提示词很强，但它把“产品目标”“工程行为”“知识检索”“自我升级”“版本链管理”全部混在一层里了。按照 Codex 官方的最佳实践，更好的做法是把它**拆层**：`AGENTS.md` 负责 durable guidance，skills 负责可复用流程，plugins 负责分发，MCP 负责接外部系统，subagents 负责并行、边界清晰的专门任务，automations 只在流程足够稳定后用于定时运行。换句话说，**不要把一切埋进一个万能提示词；把它变成一个可维护的代理操作系统**。citeturn27view0turn9view5turn15view4turn10view2turn29view1

我建议你把这段长提示词改写成下面四层：

第一层是 **仓库级 `AGENTS.md`**。这里只写每次都必须遵守的东西：目标 CLI 的语言、模块边界、测试命令、发布门禁、插件安全模型、什么叫 done。Codex 会在开始工作前自动读取 `AGENTS.md`，并按“全局 → 仓库 → 子目录”的顺序叠加；更靠近当前目录的文件会覆盖更上层规则。也就是说，`AGENTS.md` 应该成为你工程的“代理宪法”，而不是产品文案。citeturn29view0turn27view0turn27view2

第二层是 **skills**。凡是会重复出现的开发动作，都不要反复贴长 prompt，而要沉淀成 skill，比如：`$scaffold-cli`、`$plugin-api-guard`、`$import-and-upgrade`、`$release-captain`、`$evolution-loop`。Codex 官方明确把 skill 定义为可复用工作流的作者格式，而 plugin 只是技能和集成的分发单元。你要做的是先把流程跑通，再把流程“技能化”，最后再决定是否打包成 Codex plugin 给团队共享。citeturn9view5turn15view3turn15view4turn9view4

第三层是 **MCP**。凡是仓库外的知识与动作——内部文档、设计规范、issue tracker、监控面板、私有知识库——都不要直接塞进 prompt，而是通过 MCP 接进来。MCP 的价值不只是“多一个工具”，而是把“上下文”“动作”“模板”与本地代码解耦，让主代理只在需要时加载。对于你的场景，MCP 应该服务于“导入已有工程并理解上下文”“查设计/规则”“查发布状态”“查依赖漏洞数据”，而不是让代理无约束地接触整个互联网。citeturn12view0turn12view2turn12view3turn15view4

第四层是 **评测驱动提示词**。你的“自我增强”不要让它直接改写基础规则，而要让它围绕 eval loop 做持续改进：先读 `AGENTS.md`，找到打分脚本，单次只做一个聚焦改动，改完立即跑评测，记录分数与原因，直到达到阈值。这正是 Codex 官方对“困难问题”的建议用法。这里的“自我增强”对象不是安全边界，而是**实现质量、测试覆盖、性能、插件兼容性、文档一致性和演化效率**。citeturn15view2turn27view2

你可以把仓库根目录的 `AGENTS.md` 起步版写成下面这样：

```md
# Product contract

## Goal
Build a production-grade, top-tier CLI with:
- low coupling
- high security
- clear modular architecture
- a general-purpose plugin system
- import -> upgrade -> evolution workflows

## Hard constraints
- Language: Rust workspace
- Third-party plugins: Wasm-by-default
- Trusted heavy plugins: subprocess RPC only
- Do not add unrestricted network access by default
- Do not modify release/signing/policy files without separate review

## Required checks
- cargo fmt --check
- cargo clippy --workspace --all-targets --all-features -- -D warnings
- cargo nextest run
- cargo test --doc
- cargo audit
- cargo deny check
- cargo semver-checks   # when public API changes
- cargo bench / criterion # for perf-sensitive commands

## Done means
- code
- tests
- docs
- changelog note
- release impact note
- plugin/API compatibility note
```

这种写法符合 Codex 对 `AGENTS.md` 的定位：短、准、可执行，而且能直接转化为验证动作。citeturn27view0turn29view0turn22view0turn17view1turn20view0turn20view1

## 产品架构与模块边界

如果你要的是“生产级且业内顶尖”的 CLI，我建议你把本体定为 **Rust modular monolith + capability-based plugin host**。不要在 v1 就急着做分布式代理平台；先把**单体的边界做清楚**，再通过插件和 workflow 演化能力外扩。Rust 的 ownership 模型在编译期检查规则，而且没有运行时性能负担；Safe Rust 作为默认子集，适合把高风险能力局限到极小而可审计的 `unsafe` 面。对 CLI 这类强调启动速度、资源占用、跨平台一致性和长期维护的工具，这一组合非常合适。citeturn24view0turn24view1turn13search15turn24view2

工程结构上，直接用 Cargo workspace，把“稳定核心”和“易变外设”分离。Cargo workspace 允许多个 package 共享 `Cargo.lock`、共享输出目录，并对整个 workspace 统一跑命令，这非常适合你的“工程 2 → 2.1 → 2.n”演化链。citeturn24view3

我建议的目录骨架如下：

```text
auto-cli/
  Cargo.toml                # virtual workspace
  AGENTS.md
  .codex/
    config.toml
    agents/
  crates/
    cli/                    # 参数解析、help、shell completion入口
    app/                    # use case / application service
    domain/                 # 纯领域类型与规则，不碰 IO
    config/                 # 配置加载、schema、迁移
    plugin-api/             # 稳定公共 API / WIT / schema
    plugin-host/            # 插件发现、装载、权限、生命周期
    plugin-wasm/            # Wasm runtime adapter
    plugin-rpc/             # subprocess RPC adapter
    policy/                 # 权限模型、capability、allowlist
    telemetry/              # tracing / metrics / otel bridge
    importers/              # 导入已有工程/配置/脚手架
    evolution/              # eval loop orchestration
    testing/                # 测试夹具、golden files、helpers
  plugins/
    builtin/
  docs/
    architecture/
    plugin-spec/
    release/
  xtask/                    # 生成 man/completion/docs/release helper
  scripts/
    eval.sh
    smoke.sh
```

这个结构的关键不是“分更多目录”，而是**把公共 API、插件宿主、策略层、配置迁移和业务领域显式分离**。`domain` 不依赖外部 IO；`app` 只依赖 trait/interface；`plugin-host` 不知道业务细节，只负责编排；`policy` 是所有扩展点的唯一裁决者。这样耦合会自然下降，自动导入、自动升级、自动演化也不会变成“到处横穿代码”的局面。citeturn24view3turn21view0turn21view4turn21view5

命令行 UX 方面，直接以 `clap` 为基础。`clap` 对 subcommand 的组织是成熟的，`clap_complete` 可以生成多 shell completion，`clap_mangen` 可以生成 man page；这三件事是“顶尖 CLI”几乎必须具备的基础体验。日志与链路诊断建议统一走 `tracing`，如果你后面接可观测平台，再桥接到 OpenTelemetry。citeturn24view4turn24view5turn24view6turn24view7turn23search2turn23search7

插件系统上，我建议你**不要做动态链接库插件**，而采用双层插件模型：

其一，**第三方插件默认用 Wasm**。Extism 明确把基于 WebAssembly 的插件系统定位为“语言无关、宿主可嵌入、默认沙箱安全”；Wasmtime 也把“执行不可信代码的沙箱”作为核心目标，强调 import/export 边界、内存隔离和越界检查。再加上 WebAssembly Component Model 与稳定的 WASI 0.2，你能够得到一个更通用、长期更稳的插件 ABI。citeturn21view0turn21view1turn21view2turn21view3

其二，**可信重插件走 subprocess RPC**。成熟的 RPC 插件架构已经证明了两个工业价值：插件进程崩溃不会拖垮宿主；插件工件可以做 checksum / TLS / catalog 校验。对“需要调用本地二进制、长期运行、需要更高吞吐、或者短期无法迁移到 Wasm”的插件，这是比动态库更好的妥协方案。citeturn21view4turn21view5

因此，v1 的插件策略应该写死为：**Wasm first，RPC second，in-process native plugin never**。这会极大降低你的安全面和耦合面。

## 用 Codex 落地的操作流程

先说最重要的一句：**用 Codex app 做“项目指挥”，用 Codex CLI 做“可脚本化执行”，让二者共享配置与规则层**。官方文档已经把 Codex app 定义成桌面 command center，而 CLI/IDE/app 又共享同一套配置思路；这意味着你完全可以用 app 跑并行 thread、review、worktree 和 automations，同时用 CLI 承担 `exec`、非交互检查、脚本化迭代和本地回归。citeturn10view0turn28search15turn27view0

第一步，先把 **Codex 本身的安全缺省值**收紧，而不是一上来开全权限。Codex 文档明确把 `approval_policy`、`sandbox_mode`、permission profile、web search mode、project trust 作为核心控制点；本地默认是 sandbox 边界内读写、网络关闭，web search 可以保持 cached 以降低来自任意实时网页的 prompt injection 暴露。你要的是一个长期维护的生产工程，不是一次性 demo，所以应该从 tight-by-default 开始。citeturn9view6turn9view7turn26search0turn26search1

推荐先建立一个用户级的 `~/.codex/config.toml`：

```toml
approval_policy = "on-request"
sandbox_mode = "workspace-write"
default_permissions = ":workspace"
web_search = "cached"
project_root_markers = [".git"]
allow_login_shell = false

[shell_environment_policy]
include_only = ["PATH", "HOME", "USER", "TMPDIR", "TEMP"]

[otel]
log_user_prompt = false
```

这不是唯一配置，但它体现了你要的方向：网络谨慎、权限收敛、可审计、对环境变量白名单化。citeturn26search0turn26search1

第二步，创建仓库后，不要立刻让 Codex 写代码，先让它生成并完善 `AGENTS.md`。Codex 官方把 `/init` 视为快速起点，但更重要的是你后续要把“编译、测试、lint、安全检查、发布门禁、插件策略、done 定义”手工补齐。`AGENTS.md` 越短越好，但必须能指导 Codex 自动做出正确动作。以后只要 Codex 重复犯错，就把该规则上收进 `AGENTS.md`，形成真正的反馈闭环。citeturn27view0turn29view0turn27view2

第三步，用 **Plan mode / 架构线程**做一次纯架构设计，不写实现。官方最佳实践明确建议复杂任务先 plan；因此你的第一条正式任务不应是“开始生成工程”，而应是“先输出 RFC 和目录草案，再等我审核”。你可以在 Codex app 新建一个 Local 线程，提示它先读 `AGENTS.md` 再输出 `docs/architecture/rfc-0001.md`、workspace 结构、命令拓扑、插件 capability 模型、风险登记表。这样做的目的，是把“万能长 prompt”压缩成“可审查的架构工件”。citeturn14search1turn15view0turn15view1

我建议你第一条真正的工作提示词写成这样：

```md
先阅读 AGENTS.md，不要立刻编码。

目标：
构建一个生产级、低耦合、高安全、模块化、可扩展的 Rust CLI，
并支持：
- 从 idea 生成工程
- 导入已有工程并升级
- 评测驱动的持续演化
- 通用插件系统

先只做设计，不做实现。请输出：
1. docs/architecture/rfc-0001.md
2. Cargo workspace 结构
3. command tree 草案
4. plugin capability model
5. 风险与非目标
6. v0.1 垂直切片范围

约束：
- 第三方插件默认 Wasm
- 高权限插件只能 subprocess RPC
- 不要默认开启网络
- 不要修改 release/signing/policy 设置
- 所有建议都要绑定验证方式

完成后停止，等待下一步。
```

这条 prompt 和 Codex 官方的工作流高度一致：先 context，后 plan，再 implementation。citeturn15view0turn15view1turn27view0

第四步，在 app 里开启 **Git worktree 驱动的并行开发**。Codex app 官方把 worktree 作为并行隔离的核心：同一 repo 可以在多个独立代码树上并行尝试，不互相踩文件；对 Git 仓库来说，automations 默认也可以跑在独立 worktree。你的理想分工是：主线程只保留架构与合并判断；实现、测试补强、文档、插件 API 设计全部在独立 worktree 线程里完成。citeturn10view1turn25view0turn10view2

第五步，给每个 worktree 配 **local environment 和 actions**。Codex app 的 local environments 支持把 setup script 和常用动作放进 `.codex` 目录并提交进仓库，这样每个 worktree 新建时都能先自动装依赖、预构建、预生成代码，再通过 actions 一键执行 `cargo nextest run`、`cargo audit`、`cargo bench` 等常用任务。对你这种“代理长期演化工程”的场景，这一步不是锦上添花，而是基础设施。citeturn10view3

第六步，**subagents 只用于读多写少的 bounded work**。Codex 官方明确提醒：subagents 能减轻上下文污染、上下文腐化，并适合探索、测试、triage、总结之类的子任务；并行写代码则更容易发生冲突。因此你的推荐分工是：一个 subagent 研究命令树与 UX，一个研究插件 ABI，一个研究 release 流程，一个研究现有工程导入策略；它们把摘要返回主线程，由主线程做决策与排期。实现阶段尽量用“一个 worktree 一个主题”的方式，而不是“一堆 subagent 同时写”。citeturn29view1turn29view2

第七步，**先做一个极窄但完整的垂直切片**。不要试图一次实现“生成工程 + 导入工程 + 自我增强 + 自动进化”全套。v0.1 应该只包含：`init`、`import`、`plugin list`、配置加载、统一日志、一个最小 importer、一个最小 Wasm 插件、一个最小 eval loop。这样你能尽快拥有可执行 CLI、可验证 API、可测性能和可发布工件。Codex 官方也明确强调：复杂工作要拆小，让代理更容易验证，用户也更容易 review。citeturn15view0turn27view0

第八步，每完成一个主题分支，都先跑 **`/review`** 或 app review pane 再合并。Codex CLI 的 `/review` 会启动独立 reviewer 读取 diff，不动 working tree；app 也有 review pane 来看变更、给行级反馈。你要把它当成“第二双眼睛”的常规流程，而不是例外流程。citeturn30search0turn30search6turn30search5

## 让自动演化可控

真正能让你的“工程 2 → 2.1 → 2.n”成立的，不是“代理永远有空”，而是**有分数、有日志、有边界的迭代系统**。Codex 官方关于困难任务的建议非常直接：给代理一个 evaluation system，让它一轮一轮改、改完就评，直到目标分数达标。用在你的 CLI 上，最合适的就是做一个统一 `scripts/eval.sh`，将以下维度汇总成总分：功能正确性、冷启动时间、RSS 峰值、命令帮助与 completion 完整性、插件 ABI 兼容性、安全检查通过率、文档同步情况。citeturn15view2

你的“自我增强”应该被实现为：**代理可以优化实现、补 tests、补 docs、优化 skill、补 MCP 查询路径，但不能静默修改根安全边界**。原因很简单：Codex 的项目级 `.codex/config.toml`、project-local hooks 等只有 trusted project 才会加载，安全和权限行为又由 sandbox/approval/profile 控制；这些本身就是边界配置，不应该被自动演化线程随意改写。最好的制度是：这类改动只能由代理生成单独 diff 或 PR，并且必须经过 review。citeturn26search1turn26search0turn9view6

一旦某个演化流程稳定了，就把它从“长 prompt”沉淀成 **skill**，再决定要不要做成 **Codex plugin** 分发。官方建议也正是这个顺序：workflow 先 skill 化，plugin 只是在要跨团队共享时才需要。对你来说，最先值得沉淀的 skill 不是“万能造物主”，而是这些具体动作：导入工程静态体检、公共 API 变更审计、插件兼容性回归、release 准备、文档漂移检查。citeturn15view3turn15view4turn9view4

对于**周期性演化**，等流程稳定后再上 automations。Codex app 的 automations 可以设项目、prompt、频率、执行环境，还可以跑在独立 worktree；但项目级 automation 需要 app 保持运行、项目目录在磁盘上可用，所以本地桌面 automations 更适合“日常维护”和“节律性检查”，而不是你唯一的长期后台平台。适合自动化的任务包括：依赖审计、release note 草稿、CI 失败归因、`AGENTS.md` 漏洞建议、文档/命令漂移扫描。citeturn10view2turn10view5turn27view0

另外，既然你的系统要求“自动分析互联网资源”，我建议把 **web search 默认保持 cached**，把 live search 只留给单独的 research 线程或明知需要最新信息的任务。Codex 官方专门说明 cached mode 能降低来自任意实时网页的注入暴露，但仍应把网络结果当作不可信输入。对于高安全工具，这个默认值非常重要。citeturn26search0turn30search18

## 质量、安全与发布基线

测试层面，不要只停留在单元测试。Rust 这套工具链已经能把“顶尖 CLI”的质量门做得很厚：`cargo-nextest` 适合高可靠、快得多的测试运行；doctest 需要单独跑；`proptest` 适合命令解析、配置迁移、插件 manifest、状态机式工作流的属性测试；`cargo-fuzz` 是官方推荐的 Rust fuzzing 入口；`Criterion.rs` 则能做统计驱动基准并自动发现性能回退。对 CLI 来说，最应该拿去做属性测试和 fuzz 的区域，是解析器、配置文件、插件输入、导入器和任何会读外部数据的边界层。citeturn22view0turn22view1turn22view2turn22view3

供应链与二进制可验证性方面，建议把检查拆成四层：**依赖漏洞**、**依赖策略**、**二进制可审计性**、**SBOM/attestation/signature**。`cargo-audit` 扫 RustSec advisory，`cargo-deny` 管控漏洞、许可证、来源与重复版本，`cargo-auditable` 能把依赖树嵌进生产二进制，`cargo-cyclonedx` 可以生成 SBOM。然后在 CI 中为 release artifact 生成 entity["company","GitHub","developer platform"] artifact attestation，并结合 Cosign 做签名与验证。GitHub 文档还明确指出：artifact attestations 本身可达到 SLSA Build Level 2，而把构建步骤固化进 reusable workflow 则有助于更高等级的构建供应链保证。citeturn17view1turn20view0turn19search2turn17view3turn17view6turn17view7turn17view5turn17view2

发布与版本治理方面，建议直接采用一套标准组合：**SemVer + Conventional Commits + Keep a Changelog + release-plz + cargo-dist**。SemVer 强调公共 API 的明确声明和主次补丁递增规则；Conventional Commits 能把 `feat` / `fix` / `BREAKING CHANGE` 映射到版本变化；Keep a Changelog 让变更说明对人类可读；release-plz 能基于 Conventional Commits、SemVer 和 cargo-semver-checks 自动生成 release PR、更新 changelog 并执行发布；cargo-dist 则把“build/installers/distribution”一整套打通。你的插件 API、配置 schema 和 CLI 行为兼容性都应该被纳入 public API 范畴。citeturn18view2turn18view4turn18view3turn18view0turn18view1turn17view0turn20view1

CI/CD 拓扑上，我建议至少准备四类 workflow：`ci.yml`、`security.yml`、`release-pr.yml`、`release.yml`。CI 用 matrix 跑 Linux/macOS/Windows；公共步骤抽成 reusable workflows；对同一分支用 concurrency group 保证只保留最新一轮运行，避免旧 run 争资源。这样既能满足跨平台 CLI 的基本验证，也能让演化链在规模上保持可控。citeturn25view1turn25view2turn25view3

## 参考项目的启发与取舍

对你给出的 AutoResearchClaw，我的建议是：**借鉴其“流程化研究工程”和“质量防线”，不要照搬其“全自动神话”**。它的 README 和测试文档表明，这个系统强调 23 阶段流水线、claim verification、watchdog、branch exploration、CLI/WebSocket/MCP adapters；而较新的 v0.4.0 版本则已经明确转向 HITL co-pilot，加入多种干预模式、成本护栏、分支比较和交互式审批。这个演化方向很能说明问题：当系统变得足够复杂、昂贵、可造成真实后果时，工业方案会自然走向“自动化主导 + 人工把边”。对你的 CLI 产品，这个教训尤其重要。citeturn9view3turn9view0turn9view1

对 CL4R1T4S，我的结论更直接：**它更适合当红队材料，不适合当架构蓝图**。这个仓库的定位是系统提示词透明化、可观察性和“leaked prompts”集合；你可以把它的价值限定在两件事：第一，拿来做提示词泄漏/边界逃逸/工具误用的对抗测试素材；第二，提醒自己不要把产品能力绑死在“只要 prompt 够长就能稳定执行”的幻觉上。它不是你工程 1 的实现模板，但它是你安全测试集的一部分。citeturn9view2

所以，真正应该吸收进你方案里的，不是“无人神代理”叙事，而是这三点：**把流程外化成工件、把质量外化成评测、把危险动作外化成门禁**。这三件事一旦完成，你的系统就会从“一个会写代码的代理”变成“一个可持续迭代的工程平台”。citeturn9view1turn15view2turn27view0

## 开放问题与边界

有几个问题在真正开工前最好尽快定下来。第一，如果你的主开发环境是 Linux，官方目前把桌面端正式文档集中在 macOS 和 Windows，Linux 更适合走 Codex CLI；这不影响方案本身，但会影响你对 app automations、review pane 和桌面化流程的依赖程度。citeturn10view0turn24view2

第二，你必须尽早定义**插件信任分级**：哪些插件是纯计算、哪些可读文件、哪些可写工作区、哪些可联网、哪些可访问外部凭证。这个问题决定你是以 Wasm capability 为主，还是更依赖 RPC 子进程隔离；一旦迟迟不定，插件系统很容易反过来污染核心模块边界。相关底层能力已经很清楚，但你的产品策略仍需你自己拍板。citeturn21view0turn21view2turn21view4turn21view5

第三，你要明确这个 CLI 是 **human-first**、**automation-first**，还是二者并重。如果它主要给人用，那就优先打磨 help、subcommand 命名、completion、man page、彩色/非彩色输出和错误可读性；如果它主要给脚本和代理调用，那就要把 JSON 输出、稳定 exit code、API/ABI 兼容性和 semver 承诺放在比交互体验更高的位置。这个选择会直接改变命令树设计、plugin API 设计和回归测试集合。citeturn24view4turn24view5turn24view6turn18view2turn20view1

如果你只问“下一步现在该做什么”，我的答案只有一句：**先不要让 Codex 写业务代码；先让它在一个安全默认配置下，为你的仓库建立 `AGENTS.md`、workspace 骨架、plugin capability 规范、`eval.sh`、CI 基线和 release 门禁。** 当这些地基到位后，再让它进入实现阶段，你的“自动生成 → 自动导入 → 自动演化 → 自我增强”才会真正可落地，而不是一次性表演。citeturn27view0turn29view0turn15view2turn9view6