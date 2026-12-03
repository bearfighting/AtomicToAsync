# Rust Concurrency Lab

> **From Atomics to Async — Understanding Rust Concurrency by Building It**

## 1. 项目定位

`rust-concurrency-lab` 是一个以 Rust 为载体的开源并发系统实验室与可执行教材。通过从零构建同步原语、并发数据结构、任务调度器和异步运行时，建立从硬件内存模型到操作系统 I/O 的完整知识体系。

核心问题不是如何调用 Tokio，而是为什么需要 Tokio 中的各种机制、这些机制如何组合、如何验证正确性，以及不同设计之间存在什么取舍。

### 1.1 项目目标

- 理解 Rust 所有权、Send/Sync、UnsafeCell 与并发安全的关系。
- 掌握 Atomic、内存顺序、happens-before 与同步协议。
- 实现典型同步原语和并发数据结构。
- 理解线程阻塞、唤醒、任务分配与工作窃取。
- 掌握 Future、Pin、Poll、Context、Waker 和异步状态机。
- 构建单线程及多线程异步运行时，支持定时器、异步同步和网络 I/O。
- 建立可重复的正确性验证、性能实验和源码对照体系。
- 在代码和架构稳定后，形成与实现和验证材料对应的教材及实际应用示例。

### 1.2 非目标

- 不追求 Tokio API 完全兼容，不作为生产级运行时发布承诺。
- 不追求所有组件无锁，不为优化而牺牲可解释性。
- 不自行实现操作系统、编译器或 CPU 原子指令。
- 不强制所有实验组件进入最终运行时；危险或不成熟实现必须隔离。
- 第一阶段不支持所有操作系统、TLS、完整 HTTP、分布式调度或 io_uring。

### 1.3 默认技术决策

| 项目 | 默认选择 |
|---|---|
| 语言 | Rust stable，Edition 2024 |
| 实验工具链 | Nightly，仅用于 Miri、Sanitizer 等需要的工具 |
| 平台 | Linux x86_64 优先；条件允许时验证 ARM64 |
| 构建 | Cargo library crate；需要独立边界后再扩展为 workspace |
| 教材 | 代码与架构稳定后启动；工具与语言策略届时再确定 |
| I/O | Linux epoll 实验，随后提供 mio 后端 |
| 许可证 | MIT OR Apache-2.0（建议，待确认） |
| 开发模式 | 人主导契约与架构，AI 辅助实现和验证 |

## 2. 总体架构

```mermaid
flowchart TD
    App[Examples / Applications] --> Runtime
    Runtime --> Executor
    Runtime --> Timer
    Runtime --> Reactor
    Runtime --> BlockingPool
    Executor --> Task
    Executor --> Scheduler
    Task --> Core[std Future / Waker]
    Scheduler --> Collections
    BlockingPool --> Channels
    AsyncSync --> Core
    AsyncSync --> Sync
    AsyncIO --> Reactor
    Timer --> Core
    Reactor --> Core
    Reactor --> OS[OS APIs]
    Channels --> Sync
    Collections --> Sync
    Sync --> Atomics[std Atomics / UnsafeCell]
```

箭头表示概念依赖，不要求每条箭头都对应 crate 依赖。异步同步组件不依赖具体 Runtime；Future 通过标准 Waker 接口与执行器协作。Reactor、Timer 和 Executor 可以共享事件循环，但职责必须分离。

### 2.1 组件职责

| 组件 | 职责 | 不负责 |
|---|---|---|
| sync | 线程同步、等待与所有权保护 | 异步任务调度 |
| collections | 并发容器、队列 | 线程生命周期 |
| channels | 消息传递、关闭与背压 | 调度策略 |
| thread-pool | 阻塞任务执行 | Future poll |
| async-core | Future 组合器、基础异步实验 | OS I/O |
| task | Future 所有权、任务状态与完成结果 | 调度策略 |
| scheduler | 就绪队列、任务分配与通知 | Future 业务逻辑 |
| executor | 独占 poll、驱动任务 | 网络协议 |
| timer | 到期检测与唤醒 | 直接执行 Future |
| reactor | I/O 注册、readiness 与唤醒 | 应用层协议 |
| async-io | 非阻塞资源的异步接口 | 调度策略 |
| runtime | 组件装配、生命周期、公开入口 | 底层算法实现 |

## 3. 仓库结构

以下为演进目标，不在初始化时一次性创建全部 crate。早期优先使用模块，待边界稳定后拆分。

```text
rust-concurrency-lab/
├── Cargo.toml
├── rust-toolchain.toml
├── README.md
├── PROJECT_PLAN.md
├── AGENTS.md
├── CONTRIBUTING.md
├── LICENSE-MIT
├── LICENSE-APACHE
├── .github/workflows/
├── crates/
│   ├── sync-primitives/
│   ├── concurrent-collections/
│   ├── channels/
│   ├── thread-pool/
│   ├── async-core/
│   ├── async-sync/
│   ├── task/
│   ├── scheduler/
│   ├── executor/
│   ├── timer/
│   ├── reactor/
│   ├── async-io/
│   └── runtime/
├── experiments/
│   ├── memory-model/
│   ├── false-sharing/
│   ├── lock-contention/
│   └── scheduling/
├── examples/
│   ├── producer-consumer/
│   ├── parallel-computation/
│   ├── echo-server/
│   ├── kv-server/
│   └── http-server/
├── book/
│   ├── book.toml
│   └── src/
├── docs/
│   ├── architecture/
│   ├── adr/
│   └── benchmarks/
└── tools/
```

## 4. 实施路线

优先级：P0 表示长期主线候选，P1 表示深入学习，P2 表示可选研究；它们不代表近期交付范围。实际顺序和验收按 [ROADMAP.md](ROADMAP.md) 执行，未进入当前里程碑的组件不构成阻塞。

### Phase 0 — 工程初始化

- [ ] P0 建立单一 library crate、README、PROJECT_PLAN、AGENTS 和基础贡献说明。
- [ ] P0 配置 fmt、Clippy、单元/集成测试与 doctest 的基础 CI；Loom/Miri 在首个适用组件出现时加入独立检查。
- [ ] P0 建立组件设计模板、必要的 ADR 和实验报告模板。
教材骨架、示例和发布流程在达到第 16 节门槛前不启动。

**验收：** 全新 checkout 可以运行基础检查；文档明确依赖政策与实验代码边界。

### Phase 1 — Atomics & Memory Model

**理论：** CPU cache、cache line、false sharing、原子性、modification order、happens-before、Relaxed、Acquire/Release、AcqRel、SeqCst、CAS、UnsafeCell、Send/Sync。

| ID | 实现或实验 | 优先级 | 验收重点 |
|---|---|---|---|
| A01 | AtomicCounter | P0 | 并发计数无丢失；解释 Relaxed 适用范围 |
| A02 | CAS update loop | P0 | 处理 CAS 失败与重试 |
| A03 | Message publication | P0 | Release/Acquire 发布协议；Loom 正反例 |
| A04 | SpinLock + Guard | P0 | 独占访问、RAII、正确 trait bounds |
| A05 | CachePadded / false sharing | P1 | 可复现实验；说明平台差异 |
| A06 | Arc / Weak 教学实现 | P1 | 引用计数、最后一次析构、弱引用升级 |
| A07 | Litmus tests | P1 | Store buffering 等模型实验，不构造真实 UB |

**里程碑：** 能解释每个 atomic ordering 的作用，而非默认使用 SeqCst 或依靠压力测试证明安全。

### Phase 2 — Synchronization Primitives

**理论：** spinning、parking、futex、等待谓词、公平性、饥饿、死锁、锁的 poisoning 策略。

| ID | 组件 | 优先级 | 演进路线 |
|---|---|---|---|
| S01 | TicketLock | P1 | FIFO ticket；处理计数回绕约束 |
| S02 | Mutex | P0 | spin → park/unpark → Linux futex |
| S03 | Condvar | P0 | 谓词循环、原子释放与等待协议 |
| S04 | OnceCell | P1 | 未初始化/初始化中/已完成；panic 恢复 |
| S05 | Semaphore | P0 | permit RAII、等待与唤醒 |
| S06 | RwLock | P1 | 读者优先与写者优先对比 |
| S07 | Barrier | P1 | generation 与重复使用 |
| S08 | WaitGroup | P1 | 完成计数、生命周期契约 |

**关键约束：** 不丢失唤醒；Guard 不得突破独占访问；明确公平性与 panic 行为；park/unpark 的 token 语义不能被错误当作计数信号量。futex 版本限定平台并隔离 unsafe/FFI。

**里程碑：** 在不同竞争程度下比较 std Mutex、parking_lot 和教学实现，解释用户态 fast path 与内核等待的区别。

### Phase 3 — Concurrent Collections & Channels

**理论：** 线性化点、阻塞/无锁/等待自由、ABA、内存回收、容量限制与背压。

| ID | 组件 | 优先级 | 演进路线 |
|---|---|---|---|
| C01 | BlockingQueue | P0 | Mutex + VecDeque + Condvar |
| C02 | OneShot | P0 | 单次发送、关闭与 Drop |
| C03 | SPSC Channel | P0 | 锁版本 → 有界 ring buffer |
| C04 | MPSC Channel | P0 | 有界/无界、Sender clone |
| C05 | MPMC Channel | P0 | 多消费者、关闭、timeout |
| C06 | Broadcast Channel | P1 | 每订阅者进度、lag 语义 |
| C07 | Sharded HashMap | P1 | 分片锁与锁粒度 |
| C08 | Treiber Stack | P1 | CAS + 安全回收机制 |
| C09 | Lock-free Queue | P2 | 先学习 epoch reclamation，再实现 |
| C10 | Work-stealing Deque | P1 | 锁保护参考版本，随后研究 Chase-Lev |

**Channel 契约：** 明确最后一个 Sender/Receiver 消失后的行为、剩余消息是否可读、满队列等待、关闭与发送竞争、错误时消息所有权归属。不得把裸指针 CAS 当作完整的无锁算法；回收协议是正确性的一部分。

**里程碑：** 完成有界 MPMC producer-consumer 应用，验证不重复、不丢失、正确关闭和背压。

### Phase 4 — Thread-based Execution

| ID | 组件 | 优先级 | 验收重点 |
|---|---|---|---|
| T01 | Fixed ThreadPool | P0 | 全局队列、固定 Worker |
| T02 | Job / JoinHandle | P0 | 返回结果、panic 策略 |
| T03 | Shutdown | P0 | 拒绝新任务、drain 或取消、join |
| T04 | CancellationToken | P1 | 协作式取消，不强杀线程 |
| T05 | Local queues | P1 | 任务分配与负载不均实验 |
| T06 | Work stealing | P1 | 本地队列、窃取、空闲通知 |

**里程碑：** 实现并行计算和批处理任务；对比不同调度策略的吞吐、尾延迟、负载分布。避免 worker 内同步等待同一线程池任务导致死锁，明确是否支持嵌套提交。

### Phase 5 — Async Language Foundations

**理论：** Future 的惰性执行、状态机、Pin 的地址稳定性约束、Waker 的线程安全语义、poll 契约、组合与取消。

| ID | 实验 | 优先级 |
|---|---|---|
| F01 | 手动 poll Ready / Pending | P0 |
| F02 | 手写 async 状态机 | P0 |
| F03 | Pin / Unpin 与 pin projection | P0 |
| F04 | 基于 std::task::Wake 的 Waker | P0 |
| F05 | RawWaker 引用计数实验 | P1 |
| F06 | Map / Then / Join / Select / Fuse | P0 |
| F07 | YieldNow | P0 |
| F08 | Stream 与异步迭代 | P1 |

使用标准 Future/Poll/Context/Waker 作为真实互操作接口，不在正式运行时重新发明不兼容的 Future trait。自引用实验须遵守 pinning 契约；禁止通过不安全移动制造 UB。

**里程碑：** 手动推进组合 Future，解释 Pending 后如何重新被 poll、Select 如何处理未完成分支，以及 Drop 对取消的意义。

### Phase 6 — Single-thread Async Runtime

| ID | 组件 | 优先级 | 验收重点 |
|---|---|---|---|
| R01 | block_on | P0 | 正确等待唤醒，不忙轮询 |
| R02 | Task / ReadyQueue | P0 | 多 Future、独占 poll |
| R03 | spawn / JoinHandle | P0 | 结果、panic、生命周期 |
| R04 | Task notification | P0 | wake during poll、重复 wake、跨线程 wake |
| R05 | Timer / Sleep | P0 | BinaryHeap、单调时钟、取消 |
| R06 | Timeout / Interval | P1 | 明确超时与 tick 策略 |
| R07 | AsyncOneShot / Notify | P0 | 注册与通知竞争 |
| R08 | AsyncMutex / Semaphore | P0 | 等待队列、permit、取消安全 |
| R09 | AsyncMpsc | P0 | 背压、关闭、取消 |
| R10 | Abort / Shutdown | P0 | 安全 Drop、清理等待资源 |
| R11 | LocalExecutor / spawn_local | P1 | !Send Future 与跨线程安全 Waker |
| R12 | Timing wheel | P2 | 与 BinaryHeap 对比 |

初始实现可采用 Arc、std Mutex、VecDeque、标准 Wake，先验证协议，再替换底层组件。即使单线程 executor，Waker 也可能在其他线程调用。

**里程碑：** 多任务并发 sleep、异步消息传递、任务取消与关闭，无持续空转、无重复 poll 已完成任务。

### Phase 7 — Reactor & Async I/O

**理论：** 非阻塞文件描述符、epoll、readiness 与 completion、level/edge-trigger、部分读写、WouldBlock、资源注册生命周期。

| ID | 组件 | 优先级 |
|---|---|---|
| I01 | epoll Poller 实验 | P0 |
| I02 | Registry / Reactor | P0 |
| I03 | 跨线程 event-loop notification（eventfd 或等价机制） | P0 |
| I04 | AsyncFd / readiness state | P0 |
| I05 | AsyncRead / AsyncWrite 与扩展方法 | P0 |
| I06 | TcpListener / TcpStream | P0 |
| I07 | TCP Echo Server | P0 |
| I08 | UDP / buffered I/O | P1 |
| I09 | mio backend | P1 |
| I10 | io_uring completion model | P2 |

**关键约束：** readiness 不是操作完成；处理 WouldBlock 和部分读写；避免 fd/token 重用引发陈旧事件误投递；注销和取消必须清理注册；普通文件 I/O 不假定可由 epoll 异步化。

**里程碑：** TCP echo server 支持多个并发连接、慢客户端、断开连接、部分读写、超时和优雅关闭；记录资源泄漏检查结果。

### Phase 8 — Multi-thread Async Runtime

| ID | 组件 | 优先级 |
|---|---|---|
| M01 | 多 Worker + 全局 ready queue | P0 |
| M02 | Task 状态机并发化 | P0 |
| M03 | Worker parking / notification | P0 |
| M04 | Local queues / work stealing | P1 |
| M05 | Blocking pool / spawn_blocking | P0 |
| M06 | Cooperative scheduling budget | P1 |
| M07 | Runtime shutdown / cancellation | P0 |
| M08 | Metrics / tracing | P0 |
| M09 | 优化原子任务状态与内存布局 | P2 |

**核心不变量：** 同一个 Future 不被并发 poll；运行期间的 wake 不丢失；完成任务不再次 poll；任务结果只交付一次；取消与 poll 不并发析构；空闲 worker 能被正确唤醒。协作式调度不能抢占任意长时间不返回的 poll，阻塞任务也不能保证被强制取消。

**里程碑：** 同一网络应用在单线程与多线程 runtime 上运行，验证跨线程唤醒、任务迁移、关闭、资源回收与负载分布。

## 5. Runtime 接口草案

以下仅为契约讨论起点，具体错误类型、生命周期和 shutdown 语义需在实现前审批。

```rust
impl Runtime {
    pub fn new(config: Config) -> Result<Self, BuildError>;
    pub fn handle(&self) -> Handle;
    pub fn block_on<F: Future>(&mut self, future: F) -> F::Output;
    pub fn shutdown(self) -> Result<(), ShutdownError>;
}

impl Handle {
    pub fn spawn<F>(&self, future: F)
        -> Result<JoinHandle<F::Output>, SpawnError>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static;
}
```

`JoinHandle<T>` 计划实现 `Future<Output = Result<T, JoinError>>`。默认 drop handle 不取消任务，显式 abort 请求协作式取消；shutdown 后拒绝提交。是否支持嵌套 block_on、如何处理 panic、关闭期限等需要独立 ADR。第一版无需全局 runtime context，优先显式传递 Handle。

### 5.1 Task 状态模型

```mermaid
stateDiagram-v2
    [*] --> Queued
    Queued --> Running: claim
    Running --> Waiting: Pending / not notified
    Running --> Queued: Pending / notified
    Waiting --> Queued: wake
    Running --> Completed: Ready
    Queued --> Cancelled: cancellation claimed
    Waiting --> Cancelled: cancellation claimed
    Running --> Cancelled: cancellation observed after poll
    Completed --> [*]
    Cancelled --> [*]
```

图为逻辑模型；运行中通知与取消是正交状态，需要明确原子转换和优先级。初始使用锁保护状态，之后才研究 bit flags。

## 6. 工程与架构规范

### 6.1 组件开发流程

1. Problem definition：定义问题、范围与非目标。
2. Contract：确定公开类型、接口、错误、所有权与生命周期。
3. Model：定义状态、合法转换、不变量、线性化点及进展保证。
4. Design review：比较方案，审批接口和依赖方向。
5. Reference implementation：实现最简单正确版本。
6. Validation：功能、模型、unsafe、并发边界和性能测试。
7. Comparison：与标准库或成熟实现比较。
8. Optimization：只针对已识别问题增加新版本。
9. Integration：通过验收后才接入上层组件。

### 6.2 组件文档模板

每个重要组件应包含 README、design、invariants、tests、examples、comparison；必要时增加 benches、loom tests 和 SAFETY 文档。小组件可合并文档，不机械制造文件。

```markdown
# Component Design
## Problem / Non-goals
## Public API and Ownership
## Semantics and Error Model
## State Machine
## Invariants and Linearization Points
## Progress / Fairness Guarantees
## Memory Ordering and Safety Argument
## Panic / Cancellation / Drop / Shutdown
## Alternatives and Trade-offs
## Test Matrix
## Known Limitations
```

### 6.3 依赖政策

- 核心学习实现优先 std；允许 libc/nix 用于 OS 边界。
- Tokio、Crossbeam、parking_lot 等用于对照、测试或明确标注的集成后端，不暗中替代正在学习的组件。
- 不强制自制 Arc、无锁队列等进入 runtime；优先可靠参考实现，逐个替换并复验。
- 不提前建立泛化 trait；只有真实的替换需求或稳定边界才引入抽象。
- 禁止循环依赖；底层组件不感知具体 runtime。
- 每个 unsafe 块和 unsafe Send/Sync impl 必须有具体 SAFETY 论证；启用 unsafe_op_in_unsafe_fn 检查。

## 7. 正确性验证体系

| 方法 | 目的 | 局限 |
|---|---|---|
| Unit / integration tests | 接口语义与边界 | 不能穷尽调度 |
| Loom | 有限模型中的线程交错、原子顺序 | 仅覆盖模型与搜索边界 |
| Miri | 部分 UB、别名和内存安全问题 | 不支持所有 OS/FFI 行为 |
| Proptest | 操作序列与数据结构性质 | 依赖模型与生成策略 |
| Shuttle | 调度探索与可复现并发测试 | 非完整证明 |
| ThreadSanitizer | 动态数据竞争检测 | 平台与工具链限制 |
| Stress tests | 高负载、资源生命周期 | 通过不代表正确 |
| Criterion / perf | 性能与系统行为 | 依赖环境与工作负载 |

Loom 使用独立配置和对应同步类型，不能只对普通 std atomic 代码套一层 model。Miri 与 OS 专属测试分开。测试尽量使用 barrier、受控调度、虚拟时钟，不依赖任意 sleep 判断正确性。超时仅作为防挂死保护。

### 7.1 必测场景

- 空状态、满容量、边界计数、并发 clone/drop。
- 注册等待与通知同时发生；重复通知；通知先于等待。
- panic、取消、关闭、资源析构与正常操作竞争。
- Future 在 poll 内自唤醒、跨线程唤醒、完成后残留 Waker。
- 连接断开、WouldBlock、部分读写、陈旧 I/O 事件。
- 公平性与饥饿测试（仅针对承诺的性质）。

### 7.2 CI 建议

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --doc
```

另设 Loom、Miri、Linux I/O、ARM64（可用时）检查。具体命令随 crate 和 feature 落地；上述不是已经存在的 CI 配置。

## 8. Benchmark 与可观测性

对照 std、parking_lot、Crossbeam、Tokio 或 smol 的等价语义实现。记录 CPU、OS、Rust 版本、构建参数、线程数、容量、样本数和负载模型。测试 1/2/4/8/16 线程以及低/高竞争、短/长临界区、突发与持续负载。

指标包括吞吐、P50/P95/P99 延迟、CPU、内存、上下文切换、唤醒延迟、队列长度、任务迁移和公平性。性能报告保留原始数据，不以单个 benchmark 宣称普遍优越。

运行时通过 tracing 或可关闭的事件接口记录 task_spawn、enqueue、poll_start/end、wake、steal、park/unpark、timer_fire、io_ready、complete、cancel。事件记录不能成为核心调度正确性的依赖；避免默认开启高成本追踪。

## 9. 综合应用

| 应用 | 优先级 | 验证内容 |
|---|---|---|
| Producer-consumer | P0 | Channel、背压、关闭 |
| Parallel computation | P0 | ThreadPool、任务结果 |
| TCP Echo Server | P0 | Reactor、网络 I/O、连接生命周期 |
| Mini KV Server | P0 | GET/SET/DEL/TTL、共享状态、定时器 |
| Mini HTTP Server | P1 | HTTP/1.1 子集、超时、请求大小限制 |
| Runtime Visualizer | P1 | 任务时间线、队列、Worker、唤醒与窃取 |

应用不承担生产级网络服务承诺。可视化优先读取结构化事件或离线 trace，不直接耦合调度器内部结构。

## 10. 教材规划

教材长期愿景名称：**From Atomics to Async**。教材制作、工具选择、语言安排和发布方式待代码达到第 16 节所述稳定门槛后规划；当前阶段不制作教材。

1. Introduction & Rust Concurrency Model
2. CPU, Cache and Memory Ordering
3. UnsafeCell, Send, Sync and Shared Ownership
4. Building Locks and Waiting Primitives
5. Concurrent Collections and Memory Reclamation
6. Channels and Communication Protocols
7. Thread Pools and Scheduling
8. Futures, Pinning and Wakers
9. Building a Single-thread Executor
10. Async Synchronization and Timers
11. Reactors and Non-blocking I/O
12. Multi-threaded Runtimes and Work Stealing
13. Cancellation, Shutdown and Backpressure
14. Testing, Benchmarking and Observability
15. Building Real Applications

每章包含学习目标、前置知识、问题定义、接口与不变量、参考实现、代码演化、正确性分析、实验、练习、成熟源码对照和局限。代码示例尽量引用仓库真实测试过的源码，避免教材与实现分叉。

## 11. AI 协作规则（AGENTS.md 基础）

- 人负责目标、组件边界、公开接口、关键不变量与最终安全审查；AI 提供备选设计、实现、测试与文档。
- 每次任务只修改明确范围内的组件。先输出设计与受影响接口，待批准后实现；不擅自扩大范围或修改已批准契约。
- 不为编译通过而削弱 trait bounds、删除测试、引入不必要的 clone/锁或扩大 unsafe 范围。
- 对每个非平凡 atomic ordering、unsafe impl、状态转换和等待协议给出理由。
- 实现前列出失败场景；实现后报告运行的命令、结果、未验证项目及风险。
- 不声称测试通过即证明正确；无法证明或解释的 unsafe 实现不得进入集成路径。
- 独立审查任务应以契约与测试目标为输入，重点寻找反例，而非只复述实现者的解释。
- 先提交小而完整的改动，再推进下一组件。禁止一次性生成整个运行时。

## 12. 里程碑与投入估算

以下为原长期愿景（覆盖单线程/多线程运行时与 I/O）的个人兼职学习粗略估算，不是 M0–M3 首发排期或交付承诺。首发范围须按里程碑逐项估算；包含大量 P1/P2、深入无锁研究及完整教材时可能超过 400 小时。

| 里程碑 | 内容 | P0 预计小时 |
|---|---|---:|
| v0.1 | 工程初始化、Atomic 与 SpinLock | 20–30 |
| v0.2 | 阻塞同步原语 | 25–35 |
| v0.3 | Channels 与并发容器 | 25–35 |
| v0.4 | ThreadPool | 15–25 |
| v0.5 | Future / Waker / Pin | 20–25 |
| v0.6 | 单线程 Runtime | 35–50 |
| v0.7 | Reactor 与 Echo Server | 30–45 |
| v0.8 | 多线程 Runtime | 30–55 |
| v1.0 | 综合应用、文档整理、最终审查 | 20–30 |

表内合计 220–330 小时，是覆盖原长期愿景的粗略估算，不代表近期必须完成的范围。每周投入与实际进度以 ROADMAP.md 中的里程碑验收为准。

## 13. Definition of Done

每个 P0 组件完成时：

- [ ] 职责、公开接口、错误与生命周期语义明确。
- [ ] 不变量、进展保证及关键状态转换有文档。
- [ ] 正常路径与边界测试通过。
- [ ] 适用的 Loom/Miri 等验证完成，未覆盖范围已记录。
- [ ] unsafe 与 atomic ordering 已审查。
- [ ] panic、Drop、取消、关闭语义已测试（适用时）。
- [ ] 至少一个实际使用示例；性能敏感组件有可重复 benchmark。
- [ ] 已知限制和替代设计已记录。
- [ ] 上层集成不违反依赖方向。
- [ ] 教材启动后，相关章节或导航已与实现同步；启动前维护 Rustdoc 和设计文档。

长期愿景 v1.0 完成条件：选定纳入最终版本的组件达到上述标准；单线程和多线程 runtime 均能运行 TCP Echo 与 Mini KV 示例；关闭和取消行为可验证；公开文档明确教育用途与非生产级限制。具体阶段验收见 ROADMAP.md。

## 14. 主要参考资料

- [Rust Atomics and Locks — Mara Bos](https://marabos.nl/atomics/)
- [Rustonomicon](https://doc.rust-lang.org/nomicon/)
- [Rust standard library](https://doc.rust-lang.org/std/)
- [Rust Async Book](https://rust-lang.github.io/async-book/)
- [Rust source](https://github.com/rust-lang/rust)
- [parking_lot](https://github.com/Amanieu/parking_lot)
- [Crossbeam](https://github.com/crossbeam-rs/crossbeam)
- [Rayon](https://github.com/rayon-rs/rayon)
- [futures-rs](https://github.com/rust-lang/futures-rs)
- [async-task](https://github.com/smol-rs/async-task)
- [smol](https://github.com/smol-rs/smol)
- [Tokio](https://github.com/tokio-rs/tokio)
- [mio](https://github.com/tokio-rs/mio)
- [Loom](https://github.com/tokio-rs/loom)
- [Miri](https://github.com/rust-lang/miri)
- [Shuttle](https://github.com/awslabs/shuttle)
- [Linux epoll](https://man7.org/linux/man-pages/man7/epoll.7.html)
- [Linux futex](https://man7.org/linux/man-pages/man2/futex.2.html)

## 15. 第一批开发任务

- [ ] 建立单 crate library、基础 CI 与组件设计模板。
- [ ] 实现 AtomicCounter 并解释 Relaxed。
- [ ] 实现 CAS 循环与受控并发测试。
- [ ] 建立 Acquire/Release 消息发布的 Loom 模型及错误模型反例。
- [ ] 审批 SpinLock<T>、Guard 的 API、Send/Sync bounds 和安全论证。
- [ ] 实现 SpinLock、测试 RAII 与 panic 后释放。
- [ ] 对比 std Mutex 与 SpinLock 在不同竞争条件下的行为。
- [ ] 完成 M1 代码、验证和设计审查；教材不属于此阶段交付。

---

**项目原则：先理解问题，再定义契约；先保证正确，再测量性能；先建立边界，再组合系统。**

## 16. 教材启动条件（长期规划）

教材仍是项目长期目标，但当前阶段优先把代码、接口和验证方式做扎实，不同步编写正式教材，也暂不引入 Quarto、双语维护或站点发布工作流。

当 Atomics、至少一种阻塞同步原语和一种 Channel 完成实现与审查后，评估教材启动条件：

- 核心模块边界和公开 API 经历实际使用后基本稳定。
- 关键状态机、不变量、失败语义已有文档和测试支撑。
- 适用的 Loom/Miri 验证路径已建立，未覆盖范围明确记录。
- 至少有一个端到端示例使用这些组件，且核心设计不再频繁改写。

满足条件后，再单独决定教材工具（Quarto 或其他）、语言顺序、章节范围、图示维护和发布平台。届时可以参考 `data-structures` 的 Quarto Book、双语源文件、GitHub Pages artifact/deploy 分离和最小权限 workflow；这些是可借鉴方案，不是现在的工程依赖。

近期代码里程碑、顺序和验收标准统一记录在仓库根目录 `ROADMAP.md`。本文负责项目目标、架构原则、长期组件候选与正确性要求，不重复维护近期任务清单。
