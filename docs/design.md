# 二氧化碳制取虚拟实验设计说明

本项目是《计算机图形与建模》课程实验四。学生在三维实验台上依次选择稀盐酸瓶和锥形瓶，观察装置检查、倒液、气泡与石灰水变浑浊的过程。左侧场景可旋转和缩放，右侧教学栏显示当前步骤、检查结果、液量和进度。

## 1. 程序怎么设计

| 模块 | 主要职责 |
| --- | --- |
| [窗口与输入](../src/main.rs) | GLFW 创建 OpenGL 3.3 Core 上下文。主循环区分场景与右栏的输入，推进实验并绘制每一帧。 |
| [实验逻辑](../src/experiment/state.rs) | `Experiment` 接收操作、执行校验和推进状态。每帧返回 `ExperimentSnapshot`，场景和右栏都用它读取同一份结果。 |
| [场景与相机](../src/render/mod.rs) | `Renderer` 管理 OpenGL 资源，处理绕场景旋转、缩放、器材拾取及三维绘制。 |
| [液流与气泡](../src/particles/mod.rs) | 液流粒子和[气泡](../src/render/bubbles.rs)分别在 CPU 更新，由 OpenGL 绘制。 |
| [教学侧栏](../src/render/sidebar.rs) | 读取实验快照，用 OpenGL 绘制中文提示、状态、进度条和重置按钮。 |

尺寸、器材坐标、液量和时长由 `ExperimentConfig` 提供。液量与液位用分段线性插值换算，实验校验和画面共用结果。默认倒液后锥形瓶从 30 mL 增至 60 mL，对应液面从 14 mm 升至 25 mm。校验先检查加酸量、试剂余量和导管净空，再判断液面是否严格高于漏斗管尖。任一项失败都会在倒液前停止，并在右栏显示原因。

### UML 类图

类图用 Rust 的结构体和枚举表示主要关系，字段与方法仅列出与流程相关的部分。

```mermaid
classDiagram
    direction LR
    class Experiment {
        +dispatch(action)
        +tick(dt)
        +snapshot() ExperimentSnapshot
    }
    class ExperimentConfig {
        +flask_liquid_y_mm(volume)
    }
    class ExperimentSnapshot {
        +stage
        +validation
        +flask_liquid_ml
        +flask_liquid_y_mm
        +pour_progress
        +reaction_progress
        +limewater_turbidity
        +gas_active
    }
    class ExperimentStage {
        <<enumeration>>
    }
    class Renderer {
        +pick_equipment(x, y)
        +render(snapshot, dt)
        +draw_sidebar(snapshot, window, framebuffer, cursor)
    }
    class Camera
    class Sidebar
    class ParticleSystem
    class BubbleSystem
    Experiment *-- ExperimentConfig : 保存配置
    Experiment *-- ExperimentSnapshot : 保存当前状态
    ExperimentSnapshot --> ExperimentStage : 当前阶段
    Renderer ..> ExperimentSnapshot : 读取
    Renderer *-- Camera
    Renderer *-- ParticleSystem
    Renderer *-- BubbleSystem
    Renderer *-- Sidebar
    Sidebar ..> ExperimentSnapshot : 读取
```

#### 图中各类型的职责

| 类型 | 作用 |
| --- | --- |
| `Experiment` | 掌握实验的当前状态。通过 `dispatch` 处理器材选择与重置，通过 `tick` 推进倒液与反应，并把本帧结果提供给渲染端。 |
| `ExperimentConfig` | 保存器材尺寸与位置、初始液量、倒液量和实验时长等参数。提供锥形瓶液量到液位的换算，供实验校验和场景绘制使用。 |
| `ExperimentSnapshot` | 记录一帧的实验结果，包括选中器材、校验结果、液位、进度和浑浊度。渲染器和侧栏读取同一份快照，使界面数值与三维画面一致。 |
| `ExperimentStage` | 枚举实验所处的阶段，包括等待选择试剂瓶、等待选择锥形瓶、倒液、反应、完成和失败。`Experiment` 根据阶段决定能接受哪些操作。 |
| `Renderer` | 管理场景的 OpenGL 资源，按快照更新器材姿态和液体画面，组织不透明与透明绘制。点击场景时，它调用拾取代码并返回命中的器材。 |
| `Camera` | 保存观察目标、距离、绕转角度和视野，计算绘制所用的视图投影矩阵，也负责把鼠标坐标转成拾取射线。 |
| `Sidebar` | 将快照中的步骤、检查结果、液量、进度和错误提示绘制成右栏，同时绘制重置按钮。主循环根据按钮位置判断点击，再把重置操作交给 `Experiment`。 |
| `ParticleSystem` | 在 CPU 上生成、移动和回收倒液粒子，将当前存活的粒子提供给渲染器画出液流。 |
| `BubbleSystem` | 在产气阶段生成锥形瓶内和导管出口处的气泡，更新气泡上升位置，并移除到达液面或寿命结束的气泡。 |

### UML 状态机图

```mermaid
stateDiagram-v2
    [*] --> AwaitReagent
    AwaitReagent --> AwaitFlask : 点击稀盐酸瓶
    AwaitFlask --> Pouring : 点击锥形瓶且装置校验通过
    AwaitFlask --> Failed : 容量或液封校验失败
    Pouring --> Reacting : 倒液完毕且试剂瓶回位
    Reacting --> Completed : 反应计时结束
    AwaitFlask --> AwaitReagent : 重置
    Pouring --> AwaitReagent : 重置
    Reacting --> AwaitReagent : 重置
    Completed --> AwaitReagent : 重置
    Failed --> AwaitReagent : 重置
```

等待阶段点错器材会提示正确顺序，当前阶段保持不变。倒液、反应和终态会忽略重复的器材点击。按钮或 `R` 可以重置实验，并清除液流粒子和气泡。默认倒液阶段用 1.5 秒，其中前 20% 移动试剂瓶，中间 60% 停住倒液并提升液面，最后 20% 回位。随后进入 12 秒的反应阶段。

### UML 时序图

```mermaid
sequenceDiagram
    participant U as 操作者
    participant M as main 事件循环
    participant R as Renderer
    participant E as Experiment
    participant S as Sidebar
    U->>M: 单击场景中的器材
    M->>R: pick_equipment(x, y)
    R-->>M: 命中的 EquipmentId
    M->>E: dispatch(SelectEquipment)
    loop 每帧
        M->>E: tick(dt)
        M->>E: snapshot()
        E-->>M: ExperimentSnapshot
        M->>R: render(snapshot, dt)
        M->>R: draw_sidebar(snapshot, ...)
        R->>S: draw(snapshot, ...)
        M->>M: 交换前后缓冲
    end
```

## 2. OpenGL 做了什么

| 功能 | 实现 |
| --- | --- |
| **器材建模** | [场景代码](../src/render/scene.rs)在 CPU 生成三角网格。锥形瓶和烧杯由二维截面绕轴旋转生成，内外表面表现玻璃厚度。导气管由直管段和圆弧弯头组成。位置和法线存入 VBO，VAO 描述顶点布局，OpenGL 绘制三角形。 |
| **相机与变换** | [顶点着色器](../src/render/shaders/scene.vert)用模型矩阵变换试剂瓶和其他可动物体，再乘视图投影矩阵得到裁剪空间坐标。相机和拾取共用视野参数，CPU 将鼠标位置转换成空间射线，从碰撞体中选取最近命中的器材。 |
| **深度与透明混合** | 每帧先画背景、不透明器材和标签，再画接触阴影、液体和液面、气泡及玻璃。透明部分保留深度测试，关闭深度写入，并用源 alpha 混合；同一透明层中的对象按距相机由远到近排序。液流和右侧教学栏随后绘制。 |
| **玻璃反光与折射** | [片元着色器](../src/render/shaders/scene.frag)根据视线和法线的夹角增强玻璃轮廓。锥形瓶的定向反光主要落在瓶肩和侧面。绘制烧杯前用 `glCopyTexImage2D` 或 `glCopyTexSubImage2D` 把已绘制的场景区域复制到纹理，再按杯壁法线偏移采样坐标，近似杯壁折射。这个效果使用屏幕上已有的像素。 |
| **液面、液流与气泡** | 锥形瓶液位变化时，重建液体和液面网格并上传。液流的位置与归一化年龄写入动态 VBO，由 OpenGL 以点图元绘制。[粒子着色器](../src/render/shaders/particles.frag)裁出圆形并随年龄淡出。气泡复用球体网格。右侧烧杯液体依照浑浊度改变颜色和透明度。 |
| **中文教学栏** | 文字来自嵌入程序的单通道字形纹理。矩形与文字都用二维三角形批量绘制。绘制侧栏时使用整个窗口视口并关闭深度测试，场景输入仍限制在左侧。 |

实验计时、装置校验和粒子更新由 Rust 在 CPU 上执行。OpenGL 把这些状态绘制为实时画面。

[运行方法](../README.md) · [交互验收与测试](interaction-mvp.md)
