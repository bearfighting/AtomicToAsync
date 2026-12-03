# Rust Concurrency Lab Roadmap

本文件跟踪近期工程与代码交付。项目目标、架构原则、长期组件候选和并发安全规范见 [PROJECT_PLAN.md](PROJECT_PLAN.md)；组件设计仍遵守 [AGENTS.md](AGENTS.md) 的 design-first 流程。

## 当前范围

- 先实现并验证代码，不启动正式教材制作。
- 保持单一 Rust library crate，按领域模块组织；只有出现真实依赖、发布或兼容性边界后才拆 workspace。
- 先做可解释的安全参考实现，再考虑优化和平台专属版本。
- 每个组件先审定职责、API、所有权、状态机、失败/关闭语义和验证计划，再开始实现。
- 教材、Quarto、双语维护和站点发布不属于当前里程碑。

## 里程碑

### M0 — 工程骨架

- [x] 建立 Cargo library crate、crate 根文档和模块导出约定。
- [x] 建立最小 README、忽略规则和组件设计模板。
- [x] 配置 Rust stable 基础检查：fmt、Clippy、单元/集成测试与 doctest。
- [x] 明确实验代码、平台专属代码及后续 Loom/Miri 测试的隔离位置。

**验收：** 已建立 crate 根入口和基础 CI 工作流；CI 包含 fmt、Clippy、单元/集成测试与 doctest；实验测试的位置和适用边界记录在 `docs/testing.md`。命令尚未在本地执行，首次 CI 运行仍需确认环境行为。仓库没有为了未来架构预建大量空 crate。

### M1 — Atomics 与内存模型

- [ ] AtomicCounter：明确计数溢出语义，解释 Relaxed 的适用范围。
- [ ] CAS 更新循环：说明比较失败、重试和可能的进展限制。
- [ ] Release/Acquire 消息发布：建立 Loom 正例和有意错误的反例。
- [ ] SpinLock<T> 与 Guard：先审定 API、Send/Sync bounds、独占访问和析构语义，再实现。

**验收：** 所有权和同步契约明确；每个非平凡 ordering 有理由；unsafe 块和 unsafe impl 有具体安全论证；适用的交错由 Loom 模型覆盖；RAII、panic 后释放和基本并发行为有验证；记录自旋锁的公平性与适用局限。

### M2 — 阻塞同步参考实现

- [ ] 设计并实现一个 Mutex 参考版本，或先选择 Condvar/Semaphore 作为完整组件；开始前固定接口和等待语义。
- [ ] 明确等待谓词、通知规则、虚假唤醒处理、公平性、poisoning/panic 策略和 Drop 行为。
- [ ] 需要 park/unpark 时，单独说明 token 语义及其与计数信号量的区别。
- [ ] Linux futex 仅作为独立后续实验，不混入可移植参考实现。

**验收：** 注册等待与通知竞争、重复通知、通知先于等待、panic 和关闭等适用场景有针对性验证；不丢失唤醒的论证清楚；局限和与 std 实现的差异有记录。

### M3 — Channel

- [ ] 从 Mutex + Condvar 的有界队列版本开始；在 OneShot 与有界 MPMC 中选定一个首个目标。
- [ ] 明确容量、满队列行为、最后一个 Sender/Receiver 消失、关闭与发送竞争、剩余消息处理和错误时消息归属。
- [ ] 编写 producer-consumer 示例，体现背压和正常关闭。

**验收：** 发送、接收、关闭、clone/drop 的状态转换有契约；不重复、不丢失和关闭后行为有验证；适用的并发模型已覆盖；示例可观察地展示 API 语义。

### M4 — 固定线程池

- [ ] 实现固定 Worker 与共享任务队列。
- [ ] 定义 Job、JoinHandle、结果传递和 panic 策略。
- [ ] 定义 shutdown 是 drain 还是取消，以及提交与关闭竞争时的行为。
- [ ] 明确 worker 内同步等待同池任务是否支持，避免未定义的嵌套提交死锁。

**验收：** 线程生命周期、任务结果、panic 和 shutdown 行为可验证；并行计算示例完整；吞吐优化不先于正确性基线。

### M5 — Future 基础

- [ ] 手动 poll Ready/Pending 与手写 async 状态机实验。
- [ ] 学习 Pin/Unpin 和投影约束；自引用示例遵守 pinning 契约。
- [ ] 使用标准 `Future`、`Poll`、`Context` 和 `std::task::Wake`；RawWaker 作为可选进阶实验。
- [ ] 实现少量有教学价值的组合器和 YieldNow。

**验收：** 示例与标准 Future 互操作；解释 Pending 后的唤醒来源、取消时 Drop 的作用及组合器的轮询语义；不通过不安全移动制造 UB。

### M6 — 单线程 Runtime

- [ ] 实现会等待唤醒的 `block_on`，不忙轮询。
- [ ] 实现 Task、ready queue、spawn/JoinHandle 和通知协议。
- [ ] 明确 wake during poll、重复 wake、完成后残留 Waker、任务 panic 和 runtime shutdown。
- [ ] 在基础调度稳定后实现 timer/Sleep 与一个异步单次通知原语。

**验收：** 运行中的唤醒不会丢失；同一 Future 不会重入 poll；完成任务不再 poll；worker 空闲时能等待；取消和关闭语义有测试与说明。

### M7 — 单线程 I/O

- [ ] 隔离 Linux epoll Poller 实验与 OS 相关代码。
- [ ] 实现 readiness 注册、唤醒、注销和 fd/token 生命周期管理。
- [ ] 处理 WouldBlock、部分读写、断开连接和取消清理。
- [ ] 完成 TCP Echo Server 示例。

**验收：** 明确 readiness 与 completion 的区别；陈旧事件、资源注销和 token/fd 重用有安全论证；示例能处理多连接及慢客户端；其他平台的支持范围如实标注。

### M8 — 多线程 Runtime

- [ ] 多 Worker 与全局 ready queue；并发化 Task 状态机。
- [ ] Worker parking/notification 与 runtime shutdown。
- [ ] 建立任务迁移和取消协议；再评估 local queue/work stealing。
- [ ] 需要时增加 blocking pool、协作式调度预算和 tracing。

**验收：** 同一个 Future 不被并发 poll；wake、取消、完成和析构不发生非法竞争；空闲 Worker 能唤醒；关键状态转换通过适用的 Loom/受控调度模型检查；任何优化均与简单基线对照。

## 教材启动门槛

代码达到以下条件后，再单独规划正式教材、工具与发布方式：

- M1 已完成，且至少一个阻塞同步组件和一个 Channel 达到各自验收标准。
- 核心模块边界和公开 API 经实际使用后基本稳定。
- 关键状态机、不变量、失败语义和验证范围均有文档记录。
- 至少一个端到端示例能展示这些组件如何组合。
- 近期不再预期对教材核心章节对应的设计做大幅重写。

届时再决定是否采用 Quarto Book、中英文维护策略和 GitHub Pages。发布工作流属于教材启动后的交付，不是当前代码阶段的前置条件。

## 通用完成标准

每个里程碑中的组件按适用性满足以下条件后，才进入后续依赖阶段：

- 职责、公共 API、所有权、错误、生命周期和失败语义已审定。
- 不变量、状态转换、线性化点或同步关系（适用时）有说明。
- 功能与边界行为已验证；并发组件考虑竞争、死锁、饥饿、丢失唤醒和取消安全。
- Loom、Miri 等工具按组件适用性使用，并记录其未覆盖范围；压力测试不作为正确性证明。
- unsafe、unsafe Send/Sync 和非平凡原子序有逐项论证。
- 文档说明设计原因、替代方案、性能/进展保证和已知局限。
- 有实际示例；性能敏感组件有可复现基线后才进行优化。

阶段顺序可根据学习反馈调整，但调整应更新本路线图及相关组件契约，不应默默扩大当前实现范围。
