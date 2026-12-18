# 计算机图形学课程实验｜二氧化碳制取虚拟实验

计算机图形与建模课程实验四。使用 Rust、GLFW、OpenGL 3.3 和 GLSL 构建三维实验台，演示大理石与稀盐酸反应制取二氧化碳，以及石灰水变浑浊的过程。

## 运行

支持 Windows 和 Ubuntu 22.04，默认使用 CPU 更新粒子。构建需要稳定版 Rust 和 CMake。Windows 使用 MSVC，Ubuntu 的 GLFW 构建依赖见 [CI 配置](.github/workflows/ci.yml)。

```sh
cargo run --locked --no-default-features
```

进入实验后，依次点击稀盐酸瓶和锥形瓶。左键拖动可水平平移，右键拖动可旋转视角，滚轮缩放，持续向后滚动可查看完整实验台，按 `R` 重置，按 `Esc` 退出。

点击场景左上角的「光照设置」展开或收起面板，拖动滑杆可设置主光方位（0°–360°）和强度（25%–175%）。用方向键左右旋转主光源，上下调整亮度，按 `L` 恢复默认灯光。调光不会改变实验进度。

[参数与操作手册](docs/parameters.md) · [交互验收与测试](docs/interaction-mvp.md)
