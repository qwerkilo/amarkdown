# 单一 headless 应用接缝作为功能验收测试面

功能验收测试统一通过 `tests/common/mod.rs` 的 `app_spec` / `app_with_state` 启动真实 Rune 应用，在无显示环境下驱动输入并断言可观察行为：可访问角色、名称、可见文本、几何、焦点、键盘、写入文件的字节与渲染 PNG。不引入 Cucumber/Gherkin 运行器或设备端 e2e 测试框架（例如 tester-army/e2e、Android instrumentation）。

纯逻辑与跨语言协议可以在 `#[cfg(test)]` 单元测试或已在 `docs/amarkdown-audit.md` 列出的补充协议测试中直接验证，但它们是补充，不是第二套功能验收接缝。

## Considered Options

- 引入 Cucumber/Gherkin runner，把场景翻译成 `.feature` 文件。
- 引入设备端 e2e 框架或 Android 模拟器流水线。
- 为新增 UI 组件大量补直接单元测试。

## Consequences

- 功能测试始终驱动真实应用逻辑，保持与 Android SAF/JNI 解耦。
- 真机行为（SAF、IME、TalkBack、文件关联等）继续由 `docs/android-saf-manual-verification.md` 手动清单负责并诚实标记为 UNVERIFIED。
- 测试不得依赖内部 element key 或私有状态；补充协议/单元测试必须登记在审计文档中。
