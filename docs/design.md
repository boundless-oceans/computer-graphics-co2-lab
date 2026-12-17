# 二氧化碳制取虚拟实验设计说明

本项目是《计算机图形与建模》课程实验四。学生在三维实验台上依次选择稀盐酸瓶和锥形瓶，观察装置检查、倒液、气泡与石灰水变浑浊的过程。左侧场景支持水平平移、旋转、缩放和光照调节，右侧教学栏显示当前步骤、检查结果、液量和进度。

[实验参数](#实验参数与校验) · [倒液时序](#倒液与反应时序) · [相机与拾取](#相机与拾取) · [建模](#器材与环境建模) · [光照与材质](#光照与材质) · [液流与气泡](#液流与气泡)

## 1. 程序怎么设计

| 模块 | 主要职责 |
| --- | --- |
| [窗口与输入](../src/main.rs) | GLFW 创建 OpenGL 3.3 Core 上下文。主循环区分场景与右栏的输入，推进实验并绘制每一帧。 |
| [实验逻辑](../src/experiment/state.rs) | `Experiment` 接收操作、执行校验和推进状态。每帧返回 `ExperimentSnapshot`，场景和右栏都用它读取同一份结果。 |
| [场景与相机](../src/render/mod.rs) | `Renderer` 管理 OpenGL 资源，处理相机平移、旋转、缩放、器材拾取及三维绘制。 |
| [液流与气泡](../src/particles/mod.rs) | 连续液柱由三角网格绘制，液流粒子和[气泡](../src/render/bubbles.rs)分别在 CPU 更新，由 OpenGL 绘制。 |
| [教学侧栏](../src/render/sidebar.rs) | 读取实验快照，用 OpenGL 绘制中文提示、状态、进度条和重置按钮，并在左上角绘制光照面板。 |

### 实验参数与校验

[主程序](../src/main.rs)启动时调用 `ExperimentConfig::default()` 创建配置。修改初始值时，定位到 [config.rs](../src/experiment/config.rs) 中的 `impl Default for ExperimentConfig`。结构体定义只声明字段和类型。坐标按 `[x, y, z]` 排列，单位为毫米，Y 轴向上。下表中的位置均为世界坐标。

| 功能 | 字段与默认值 | 影响 |
| --- | --- | --- |
| 试剂瓶 | `reagent_bottle_base_mm = [-135, 0, 0]`，直径 48 mm，高 105 mm | 底部中心决定初始位置。`reagent_available_ml = 100` 限定可倒出的量。 |
| 锥形瓶 | `flask_base_mm = [0, 0, 0]`，直径 86 mm，高 132 mm | `flask_capacity_ml = 250` 参与容量校验。改变尺寸后需复核液位标定和拾取范围。 |
| 液量 | `flask_initial_liquid_ml = 30`，`pour_volume_ml = 30` | 分别控制起始液量和本次加入量，两者之和决定最终液位。 |
| 长颈漏斗 | `funnel_mouth_mm = [-9, 174, 0]`，`funnel_tip_mm = [-9, 11, 0]` | 漏斗口决定倒液目标，管尖高度参与液封校验。移动漏斗时保持上下端同轴。 |
| 导气管 | `delivery_inlet_mm = [9, 112, 0]`，`delivery_bridge_y_mm = 155`，`delivery_outlet_mm = [150, 18, 0]` | 入口决定净空上限，桥高控制水平管位置，出口决定烧杯中气泡的起点。 |
| 烧杯 | `beaker_base_mm = [150, 0, 0]`，直径 62 mm，高 72 mm | 移动烧杯时应同步调整导管出口。`beaker_initial_liquid_y_mm = 29` 控制液面相对底部的高度，单改 `beaker_initial_liquid_ml = 65` 不会自动换算高度。 |

**从体积到液位。** `flask_liquid_y_mm` 在 `FLASK_CALIBRATION` 中找到包围当前体积的两个标定点，再做线性插值并加上瓶底的 Y 坐标。以默认瓶底为例，30 mL 对应 14 mm，60 mL 对应 25 mm。倒入一半时共有 45 mL，液位为 `14 + (45 − 30) / (60 − 30) × (25 − 14) = 19.5 mm`。标定表覆盖 0–250 mL，超出表范围或配置容量时返回 `None`。

**启动条件。** [state.rs](../src/experiment/state.rs) 中的 `validate_and_start` 先检查本次加入量是否为有限正数、是否不超过瓶容量的三分之一及剩余试剂量，再检查最终液位能否换算且严格低于导管入口。通过后才检查最终液位是否严格高于漏斗管尖。默认参数满足 `11 < 25 < 112`。程序按倒液结束时的预测液位判断液封。

| 单独改变一项，其他参数保持默认 | 结果 |
| --- | --- |
| `pour_volume_ml` 改为 60 mL | 最终 90 mL，液面升至 38 mm。倒液总时长不变。 |
| `funnel_tip_mm[1]` 改为 25 mm | 管尖与最终液面等高，液封失败，倒液不会开始。 |
| `pour_volume_ml` 改为 90 mL | 加入量超过 250 / 3 mL，容量检查失败，液封保持未检查。 |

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
        +draw_sidebar(snapshot, window, framebuffer, cursor, light_open)
        +set_light_slider(control, fraction)
    }
    class KeyLight {
        +azimuth_deg
        +intensity
    }
    class Camera {
        +pan_horizontal(delta_x, aspect, viewport_height)
        +orbit(delta_x, delta_y)
        +zoom(scroll_delta)
        +ray_from_window_pixel(framebuffer, window, x, y)
    }
    class Sidebar
    class ParticleSystem
    class BubbleSystem
    Experiment *-- ExperimentConfig : 保存配置
    Experiment *-- ExperimentSnapshot : 保存当前状态
    ExperimentSnapshot --> ExperimentStage : 当前阶段
    Renderer ..> ExperimentSnapshot : 读取
    Renderer *-- KeyLight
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
| `KeyLight` | 保存主光方位角与强度。键盘与滑杆修改同一份数据，渲染器每帧将其传给着色器。 |
| `Camera` | 保存观察目标、距离、绕转角度和视野，计算绘制所用的视图投影矩阵，也负责把鼠标坐标转成拾取射线。 |
| `Sidebar` | 将快照中的步骤、检查结果、液量、进度和错误提示绘制成右栏，同时绘制重置按钮。主循环根据按钮位置判断点击，再把重置操作交给 `Experiment`。 |
| `ParticleSystem` | 在 CPU 上生成、移动和回收倒液粒子，将当前存活的粒子提供给渲染器，为连续液柱补充流动细节。 |
| `BubbleSystem` | 在产气阶段生成锥形瓶内和导管出口处的气泡，更新气泡上升位置，并回收气泡，记录触及液面的位置，供着色器生成波纹。 |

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

等待阶段点错器材会提示正确顺序，当前阶段保持不变。倒液、反应和终态会忽略重复的器材点击。按钮或 `R` 可以重置实验，并清除连续液柱由三角网格绘制，液流粒子和气泡。

### 倒液与反应时序

主循环把相邻帧间隔限制在 0–0.1 秒，交给 `Experiment::tick` 累加。进度由已用时间除以阶段时长得到。跨过倒液终点时，多出的时间继续计入反应。[pour_timing.rs](../src/experiment/pour_timing.rs) 中的 `TRANSFER_START = 0.20` 和 `TRANSFER_END = 0.80` 同时约束瓶子姿态、出流和液位更新。

| 默认时间 | 状态与画面 | 主要计算 |
| --- | --- | --- |
| 0–0.30 s | 试剂瓶移向漏斗，液量保持 30 mL | `bottle_travel` 用 `t²(3−2t)` 平滑启动和停止。 |
| 0.30–1.20 s | 瓶口停在漏斗上方，液量从 30 增至 60 mL | `transferred_fraction` 将阶段进度 `p` 映射为 `clamp((p−0.2)/0.6, 0, 1)`。实际液量为初始量加上本次加入量乘该比例。 |
| 1.20–1.50 s | 停止出流，瓶子返回，液量保持 60 mL | `is_transferring` 在 `p = 0.8` 时已返回假，`bottle_travel` 逐渐回到 0。 |
| 1.50–13.50 s | 进入反应，气泡上浮，石灰水逐渐变浑浊 | `reaction_progress` 同时驱动浑浊度和大理石缩小。反应完成时 `gas_active` 关闭。 |

`pour_duration` 默认为 `Duration::from_millis(1_500)`。改为 3 000 ms 后，移动、出流和回位分别为 0.6、1.8、0.6 秒，最终液量不变。`reaction_duration` 默认为 `Duration::from_secs(12)`，改为 6 秒会让浑浊变化更快完成。两项都在 [config.rs](../src/experiment/config.rs) 中设置。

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

[Renderer::render](../src/render/mod.rs) 先调用 `update_dynamic`，把本帧的实验快照转换为模型矩阵、液体网格、颜色及粒子数据。Rust 在 CPU 上执行实验校验、计时和粒子更新。OpenGL 3.3 负责将网格、纹理与着色器参数组合成画面。当前默认实现不依赖 CUDA。

### 相机与拾取

[main.rs](../src/main.rs) 处理 GLFW 事件。[Layout](../src/render/sidebar.rs) 先划分三维视口、教学栏和光照面板的区域。鼠标在光照滑杆上按下后，拖动由滑杆处理。场景中的左键按下至释放，累计位移 `Σ(|Δx| + |Δy|)` 不超过 `CLICK_DRAG_THRESHOLD = 4` 个逻辑像素时才触发拾取。

| 操作 | [camera.rs](../src/render/camera.rs) 中的实现 | 关键参数 |
| --- | --- | --- |
| 左键水平拖动 | `pan_horizontal` 将水平像素位移换成世界距离，沿相机右向量反向移动目标点。相机位置随目标点一起移动，后续旋转围绕新目标进行。 | 每像素对应 `2 × 相机距离 × tan(有效垂直视角 / 2) / 视口高度` 毫米。距离越远，相同拖动对应的世界距离越大。 |
| 右键旋转 | `orbit` 用横向位移改变偏航角，用纵向位移改变俯仰角。`eye` 由目标点、距离和两个角度计算相机位置。 | `ORBIT_SENSITIVITY = 0.007` 弧度/像素，调大后转动更快。俯仰上限为 1.35 弧度，下限由 `min_pitch` 动态计算。 |
| 滚轮缩放 | `zoom` 将当前距离乘以 `1 − 滚轮增量 × 0.12`，再限制到 180–2550 mm。 | `ZOOM_SENSITIVITY` 控制缩放速度。在 900–1900 mm 区间拉远时，目标点累计下移 425 mm，以便看全台柜。 |

初始构图由 `camera_target_mm = [0, 67, 0]`、`camera_distance_mm = 445` 和 `camera_vertical_fov_deg = 40` 决定。增大距离会移远相机，增大视场角则在原位置容纳更宽的范围。窄窗口下 `tan_half_fov` 会补偿视角，避免左右器材被裁掉。

**从屏幕选中器材。** `ray_from_window_pixel` 将逻辑窗口坐标换成帧缓冲像素，再换成标准化设备坐标。窗口原点在左上角，因此纵坐标用 `1 − 2y / 高度`。函数将相机前、右、上三个方向按视场角和宽高比组合，得到从相机出发的单位射线。[pick](../src/render/picking.rs) 对圆柱、球和胶囊体求交，保留距离最小的正向命中。试剂瓶的碰撞体端点也经过当前瓶身矩阵变换。拾取使用简化几何体，玻璃的透明度不参与命中判断。

### 器材与环境建模

[scene.rs](../src/render/scene.rs) 中的 `build_scene` 组装实验台、器材、液体与阴影。`MeshData` 为每个顶点连续存放 6 个 `f32`，前三个是位置，后三个是法线。VBO 保存这些数据，VAO 描述顶点属性的读取方式。

| 部件 | 函数和参数 | 建模方式及调整效果 |
| --- | --- | --- |
| 锥形瓶、烧杯和试剂瓶 | `flask_profile`、`beaker_profile`、`bottle_profile`、`add_lathe` | 用一系列半径和高度描述轮廓，绕 Y 轴旋转得到顶点环，相邻环用三角形连接。相邻轮廓段法线点积大于 0.84 时共享平滑法线，使瓶肩高光连续，同时保留突变边缘。 |
| 玻璃壁和烧杯嘴 | `GLASS_THICKNESS = 2.5` mm，`GLASS_BODY_SEGMENTS = 72`，`SPOUT_ANGLE_DEG = 40` | `thick_glass_profile` 生成内外壁。烧杯使用 144 个圆周分段，`shape_beaker_spout` 同时拉伸内外壁并调整法线。杯嘴方向由角度控制，伸出量由 `depth = radius × 0.21` 控制。 |
| 导气管 | `add_delivery_tube`、`add_torus_arc` | 直管和圆弧弯头相接。`tube_radius = 3` mm 决定粗细，`bend_radius = 14` mm 决定弯曲半径，`TUBE_SEGMENTS = 28` 决定截面细分。改变管径时也要复核 `equipment_colliders`。 |
| 实验台与房间 | [add_bench](../src/render/scene/bench.rs)、[add_room](../src/render/scene/room.rs) | 台面尺寸为 1200 × 700 mm，厚 30 mm。窗框、水槽、试剂架、隔断等由模型构成，按材质合并绘制。墙面和地砖由[背景着色器](../src/render/shaders/background.frag)根据视线与平面的交点生成。 |

[scene.vert](../src/render/shaders/scene.vert) 按 `裁剪坐标 = P × V × M × 局部坐标` 变换顶点。`M` 控制物体位置与姿态，[math.rs](../src/render/math.rs) 中的 `look_at` 和 `perspective` 分别生成观察矩阵 `V` 和透视矩阵 `P`。相机近、远裁剪面为 4 mm 和 8500 mm。近裁剪面过小会降低远处深度精度，相邻的标签与瓶身容易出现闪斑。

### 光照与材质

[KeyLight](../src/render/mod.rs) 默认方位角为 −42°，面板显示等价的 318°，强度为 100%。`set_light_slider` 将滑杆位置映射到 0°–360° 和 25%–175%。左右方向键每次改变 5°，上下键改变 5 个百分点。`L` 恢复灯光，`R` 重置实验。两者互不改变对方的设置。

主光通过 `u_light = (sin θ, 1.1, cos θ, 强度)` 传入 [scene.frag](../src/render/shaders/scene.frag)。前三个分量给出光源方向，第四个控制亮度。改变角度时，玻璃亮带、桌面受光区域和近似投影一起移动。桌面投影由器材底部的半透明圆盘叠加，着色器按距离和光源方向调节透明度。

| 材质 | 代码入口 | 关键参数和效果 |
| --- | --- | --- |
| 锥形瓶 | `shade_flask` | 用视线与法线点积的绝对值判断掠射程度。`(1 − abs(N·V))³` 在轮廓处更大，增强边缘反射，正面仍能看清气泡。 |
| 烧杯 | `shade_beaker` | 将法线投影到相机右、上方向，偏移屏幕纹理采样坐标。`0.017 × 视口像素高度` 是偏移尺度，增大会增强杯壁后的图像扭曲。杯壁短线为参考刻线，未按容量标定。 |
| 琥珀色试剂瓶 | `amber_glass` | 用 `exp(−吸收系数 × 近似光程)` 衰减背景光。RGB 系数为 `(0.59, 1.32, 3.85)`，蓝色衰减最强。提高绿色系数会减少绿色透过量，使瓶身偏红。 |
| 远景 | `Renderer::render`、`u_blur` | 先绘制房间，再按相机距离对背景纹理进行九点加权采样。拉近时远景更柔和，实验器材随后绘制，保持清晰。 |

**绘制顺序。** 背景和房间之后绘制实验台、不透明器材、琥珀瓶与标签。接着保留深度测试、关闭深度写入，按层绘制阴影、液体、液面边缘、气泡及玻璃。透明颜色按 `源颜色 × α + 已有颜色 × (1 − α)` 混合。`sorted_indices` 在各层内按物体中心由远到近排序，烧杯单独留到其他玻璃之后。`capture_scene` 把已经绘制的视口复制到纹理，供后续折射采样。屏幕外或被完全遮挡的细节无法由这种方法还原。

最后绘制液流粒子和界面。`Sidebar::draw` 切换至整个窗口的视口、关闭深度测试，用二维三角形批量绘制矩形与中文。文字取自内嵌的单通道字形纹理。新增汉字时需用 [generate_ui_atlas.py](../scripts/generate_ui_atlas.py) 同步更新字形、字宽和字符表。

### 液流与气泡

**瓶口与液柱。** `bottle_pour_transform` 先将瓶口移至旋转原点，绕 Z 轴旋转，再平移到目标位置。`MAX_POUR_ANGLE_RAD = 1.68` 控制倾角大小，`MOUTH_HEIGHT_RATIO = 0.93` 将开盖后的瓶口定位在瓶高的 93%。`STREAM_OFFSET = [−6, 10, 0]` mm 表示液柱起点相对漏斗口的位置。`update_dynamic` 还会补偿瓶口中心与下侧瓶沿的偏移，让液柱接在瓶沿上。

`add_stream` 生成连续液柱，`stream_x` 使横向偏移在下落 26 mm 后归零，液柱随后沿漏斗管轴线延伸。[ParticleSystem::step](../src/particles/mod.rs) 额外生成细小亮点。默认每秒发射 240 个，寿命 350 ms，初速度 320 mm/s，向下加速度 500 mm/s²。提高 `DEFAULT_RATE_PER_SECOND` 会增加流动细节，实验实际加入量仍由 `pour_volume_ml` 决定。

**液体与浑浊度。** 锥形瓶液位与上次生成网格的高度相差超过 0.01 mm 时，`update_dynamic` 调用 `build_flask_liquid` 和 `build_flask_meniscus` 更新液体及弯月面。反应中，`limewater_color` 按进度从清澈的 `[0.62, 0.78, 0.82, 0.32]` 插值到乳白的 `[0.90, 0.92, 0.88, 0.72]`，最后一项为基础透明混合系数。`marble_scale` 按 `1 − 0.82 × 反应进度` 缩小大理石，结束时线性尺寸剩下 18%。这些变化用于表现现象，未求解反应动力学。

**气泡与波纹。** [BubbleSystem::update](../src/render/bubbles.rs) 用时间累积生成气泡。`FLASK_RATE_PER_SECOND = 22` 与 `BEAKER_RATE_PER_SECOND = 12` 相加得到每秒 34 个的生成预算，再以 0.65 的概率选择锥形瓶，其余分配到导管出口。若只想改变两处的分布，应调节分配概率。`MAX_BUBBLES = 96` 限制同时存活的总数。

气泡复用球体网格，半径为 `r` 毫米时，上浮速度为 `16 + 10r` mm/s。气泡顶部接触液面时，系统回收气泡并记录接触点、年龄和半径。每个容器保留最近 8 条记录，单条有效期 0.38 秒。`liquid_surface` 根据这些记录改变局部法线与高光，形成向外扩散的小波纹。液面平均高度由实验快照决定。

在 `draw_object` 与 `scene.frag` 之间，`u_surface` 用于选择材质分支。1 和 2 对应台面与柜体，3 对应房间，4 对应琥珀瓶，5 对应液柱，6 和 7 对应锥形瓶及烧杯液体，8 对应气泡。透明瓶壁另由 `u_flask_glass` 与 `u_beaker_glass` 控制。

## 3. 运行与验证

修改 Rust 默认值或 GLSL 源码后，在仓库根目录重新编译运行。着色器随程序编译嵌入，已生成的可执行文件不会自动读取修改后的源码。

```sh
cargo run --locked --no-default-features
cargo test --locked --no-default-features
```

[实验流程测试](../tests/experiment_flow.rs) 覆盖正常流程、液封边界、容量、重复点击和重置。相机与拾取测试覆盖平移、旋转、缩放和高分屏坐标。材质、折射和水流衔接还需要运行程序观察。调整默认值后，依赖原始数值的测试可能出现差异，应核对预期和配置是否一致。

[运行方法](../README.md) · [交互验收与测试](interaction-mvp.md)
