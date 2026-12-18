# 二氧化碳制取虚拟实验参数与操作手册

按效果查找：[操作与编译](#操作与编译) · [液量与校验](#液量与校验) · [倒液与反应](#倒液与反应) · [器材与建模](#器材与建模) · [相机与拾取](#相机与拾取) · [光照与材质](#光照与材质) · [水流与气泡](#水流与气泡) · [恢复与排查](#恢复与排查)

**最快的定位方法**　在 VS Code 中按 `Ctrl+P` 输入表中链接对应的文件路径，再按 `Ctrl+F` 搜索参数名。只记得参数名时，按 `Ctrl+Shift+F` 全局搜索，包含文件填 `src/**`。下文的修改示例彼此独立，每次从默认值开始。

## 操作与编译

### 直接运行与调节

Windows 已有 Release 构建时，打开 `target/release/computer-graphics-co2-lab.exe`。依次单击稀盐酸瓶和锥形瓶。右栏检查通过后，观察试剂瓶移动、倒液、回位以及石灰水变浑浊。

| 目的 | 操作 | 观察结果 |
| --- | --- | --- |
| 平移、旋转 | 在三维区按住左键左右拖动，或按住右键拖动 | 左键只作水平平移，右键围绕平移后的目标点旋转 |
| 查看细节或全景 | 向前滚动放大，向后滚动拉远 | 拉远后可看到完整实验台，重新拉近可观察瓶口与气泡 |
| 改变主光 | 点击左上角“光照设置”，拖动方位、强度滑杆 | 方位 0°–360°，强度 25%–175%。观察瓶肩亮带和桌面投影 |
| 微调与复原 | 左右方向键每次转 5°，上下键每次调 5 个百分点。按 `L` 或点击“恢复默认” | 只恢复灯光，实验继续运行 |
| 重做实验 | 按 `R` 或点击右栏“重新开始” | 回到初始液量，清除粒子、气泡和波纹。保留视角与灯光 |
| 恢复初始视角 | 按 `Esc` 退出后重新启动 | 重新读取编译时的默认配置 |

### 修改源码并验证

液量、时长、器材尺寸和着色器系数需要重新编译。以把反应缩短为 5 秒为例。

1. 在 VS Code 中打开含 `Cargo.toml` 的仓库根目录，按 `Esc` 退出正在运行的实验程序。
2. 打开 [src/experiment/config.rs](../src/experiment/config.rs)，定位 `impl Default for ExperimentConfig`。修改赋值行，保留逗号。`pub reaction_duration: Duration` 是字段声明，无需修改。
   ```rust
   reaction_duration: Duration::from_secs(5),
   ```
3. 按 `Ctrl+S` 保存，在仓库根目录的终端执行下列命令。Windows 使用已配置 MSVC 和 CMake 的终端。
   ```sh
   cargo run --release --locked --no-default-features
   ```
4. 依次点击试剂瓶、锥形瓶。从右栏切到“反应进度”开始计时，约 5 秒完成。此前的倒液仍为 1.5 秒。
5. 退出程序，把 `5` 改回 `12`，保存并再次运行同一命令。直接双击旧 exe 看不到源码改动，GLSL 文件也随编译嵌入程序。

## 液量与校验

**定位**　[config.rs](../src/experiment/config.rs) 的 `ExperimentConfig::default` 设置数值，[state.rs](../src/experiment/state.rs) 的 `validate_and_start` 判定能否启动。

| 搜索字段 | 默认值 | 调整效果 |
| --- | --- | --- |
| `flask_initial_liquid_ml` | 30.0 mL | 决定初始液量和起始液位 |
| `pour_volume_ml` | 30.0 mL | 决定本次加入量。最终液量等于初始量加本次加入量 |
| `flask_capacity_ml` | 250.0 mL | 本次加入量不能超过容量的三分之一。改变容量不会自动改变瓶身尺寸 |
| `reagent_available_ml` | 100.0 mL | 本次加入量不得超过可用试剂量 |
| `beaker_initial_liquid_y_mm` | 29.0 mm | 控制石灰水液面相对杯底的高度，也影响气泡上浮距离 |
| `beaker_initial_liquid_ml`、`beaker_capacity_ml` | 65.0、150.0 mL | 烧杯的体积参数。单改这两项不会换算出新的可见高度 |

`flask_liquid_y_mm` 查找 `FLASK_CALIBRATION` 的相邻标定点并线性插值，再加上瓶底 Y 坐标。默认瓶底为 0 mm。30、60、90 mL 分别对应 14、25、38 mm。倒入一半时共 45 mL，液面为 `14 + (45−30)/(60−30) × (25−14) = 19.5 mm`。标定表只覆盖 0–250 mL，单独扩大容量不会扩展标定范围。

### 四个可复现的修改

每行只替换 `config.rs` 中的一项。重新运行并点选两件器材，检查右栏。

| 替换为 | 应看到的结果 | 原因 |
| --- | --- | --- |
| `pour_volume_ml: 60.0,` | 最终 90 mL，液位 38 mm | 加入量增加，时长不变 |
| `pour_volume_ml: 0.0,` | 容量检查失败，不产气 | 加入量必须是有限正数 |
| `pour_volume_ml: 90.0,` | 容量检查失败，液封保持未检查 | 90 大于 250 ÷ 3 |
| `funnel_tip_mm: [-9.0, 25.0, 0.0],` | 容量通过，液封失败 | 管尖与预计最终液面等高。液面须严格高于管尖 |

检查使用**预计最终液位**。默认条件为 `管尖 11 mm < 液位 25 mm < 导管入口 112 mm`。入口与液面等高时，净空检查也会失败。

## 倒液与反应

| 文件与搜索词 | 默认值 | 怎么调 |
| --- | --- | --- |
| [config.rs](../src/experiment/config.rs) · `pour_duration` | `Duration::from_millis(1_500)` | 改为 `Duration::from_millis(3_000)`，移动、出流、回位分别持续 0.6、1.8、0.6 秒 |
| [config.rs](../src/experiment/config.rs) · `reaction_duration` | `Duration::from_secs(12)` | 改为 6 秒，反应进度、石灰水浑浊和大理石缩小会更快完成 |
| [pour_timing.rs](../src/experiment/pour_timing.rs) · `TRANSFER_START`、`TRANSFER_END` | 0.20、0.80 | 改为 0.15、0.85，停留出流占比从 60% 增至 70%。保持 `0 < START < END < 1`，给移动和回位留出时间 |
| [scene.rs](../src/render/scene.rs) · `MAX_POUR_ANGLE_RAD` | 1.68 rad，约 96.3° | 改为 1.72 可加大倾角。检查瓶底是否被裁切、瓶口是否仍对准漏斗 |
| [scene.rs](../src/render/scene.rs) · `MOUTH_HEIGHT_RATIO`、`STREAM_OFFSET` | 0.93、`Vec3::new(-6.0, 10.0, 0.0)` | 前者定位开盖后的瓶口，后者是水流起点相对漏斗口的偏移，单位 mm。调整后从正面和侧面检查接缝 |
| [scene.rs](../src/render/scene.rs) · `marble_scale` | `1.0 − 0.82 × 反应进度` | 把系数 0.82 改为 0.60，终态大理石线性尺寸由原来的 18% 变为 40% |

`bottle_travel` 控制瓶身姿态，`is_transferring` 控制是否出流，`transferred_fraction` 控制液量。默认 1.5 秒中，前 0.3 秒移动，中间 0.9 秒停住倒液，最后 0.3 秒回位。若只想放慢倒液，优先改总时长。

## 器材与建模

[config.rs](../src/experiment/config.rs) 使用 `[x, y, z]` 世界坐标，单位 mm，Y 轴向上。下表中的位置为底部中心或管口坐标。

| 对象 | 位置字段与默认值 | 尺寸字段与默认值 |
| --- | --- | --- |
| 试剂瓶 | `reagent_bottle_base_mm` = `[-135, 0, 0]` | `reagent_bottle_diameter_mm` = 48，`reagent_bottle_height_mm` = 105 |
| 锥形瓶 | `flask_base_mm` = `[0, 0, 0]` | `flask_diameter_mm` = 86，`flask_height_mm` = 132 |
| 烧杯 | `beaker_base_mm` = `[150, 0, 0]` | `beaker_diameter_mm` = 62，`beaker_height_mm` = 72 |
| 长颈漏斗 | `funnel_mouth_mm` = `[-9, 174, 0]` | `funnel_tip_mm` = `[-9, 11, 0]`，上下端应同轴 |
| 导气管 | `delivery_inlet_mm` = `[9, 112, 0]`，`delivery_outlet_mm` = `[150, 18, 0]` | `delivery_bridge_y_mm` = 155，控制水平管段高度 |

**联动示例**　烧杯右移 10 mm 时，同时修改以下两项，保持导管出口在杯内且低于液面。若烧杯靠近画面边界，可向后滚动查看。

```rust
beaker_base_mm: [160.0, 0.0, 0.0],
delivery_outlet_mm: [160.0, 18.0, 0.0],
```

[scene.rs](../src/render/scene.rs) 的 `add_lathe` 将二维轮廓绕 Y 轴旋转，相邻圆环用三角形连接。修改半径和高度会改变形状，修改细分数会改变圆滑程度。

| 搜索词 | 默认值 | 调节与观察 |
| --- | --- | --- |
| `GLASS_BODY_SEGMENTS` | 72 | 临时改为 12，放大看锥形瓶的多边形轮廓。烧杯使用两倍分段数 |
| `CYLINDER_SEGMENTS`、`TUBE_SEGMENTS` | 72、28 | 分别控制常用圆柱和导气管截面细分。增大会增加三角形数量 |
| `GLASS_THICKNESS`、`FUNNEL_THICKNESS` | 2.5、1.2 mm | 改变器壁厚度，俯视杯口检查内外壁。调整后复核液体与器壁的接合 |
| `SPOUT_ANGLE_DEG` | 40° | 改为 0°，杯嘴朝世界坐标 +X 方向。`shape_beaker_spout` 中的 `depth` 控制伸出量 |
| `add_delivery_tube` | `tube_radius = 3.0`，`bend_radius = 14.0` mm | 前者改管道截面半径，后者改弯头半径。改动后检查 `equipment_colliders` 中的点击范围 |

实验台见 [bench.rs](../src/render/scene/bench.rs) 的 `add_bench`，台面尺寸为 1200 × 700 mm、厚 30 mm。窗框、水槽和试剂架见 [room.rs](../src/render/scene/room.rs) 的 `add_room`。改动场景后，拉远并旋转一周检查遮挡。

## 相机与拾取

初始构图在 [config.rs](../src/experiment/config.rs)，交互限制在 [camera.rs](../src/render/camera.rs)。

| 搜索词 | 默认值 | 怎么调 |
| --- | --- | --- |
| `camera_target_mm` | `[0, 67, 0]` | 增大 Y 值使观察中心上移，画面上方留出更多空间 |
| `camera_distance_mm` | 445 mm | 试改 520，保留视角并容纳更多器材 |
| `camera_vertical_fov_deg` | 40° | 试改 50°，相机位置不变，视野变宽，器材显得更小 |
| `INITIAL_YAW_RAD`、`INITIAL_PITCH_RAD` | 0.13、0.27 rad | 分别控制初始水平方向、俯视角度。俯仰改为 0.45 可更清楚地看液面 |
| `ORBIT_SENSITIVITY` | 0.007 rad/像素 | 改为 0.0035，右键拖动同样距离时旋转角度减半 |
| `ZOOM_SENSITIVITY` | 0.12 | 改为 0.06，滚轮每格的距离变化更小 |
| `MIN_DISTANCE_MM`、`MAX_DISTANCE_MM` | 180、2550 mm | 限制缩放范围。拉远时 `zoom` 还会下移观察目标以容纳台柜 |
| `MAX_PITCH_RAD`、`GROUND_CLEARANCE_MM` | 1.35 rad、5 mm | 限制最大俯仰角和相机离台面的最低高度 |
| `NEAR_PLANE_MM`、`FAR_PLANE_MM` | 4、8500 mm | 近裁剪面过大会切掉近处物体，过小会降低远处深度精度。远裁剪面过小会裁掉房间模型 |

`pan_horizontal` 按相机距离、视场角和视口高度把水平像素位移换算成世界距离。若要让左键平移减速，可在函数内将 `delta_x * units_per_pixel` 改为 `delta_x * units_per_pixel * 0.5`。

[main.rs](../src/main.rs) 的 `CLICK_DRAG_THRESHOLD = 4.0` 表示区分单击和拖动的累计逻辑像素阈值。容易误触拖动时可以试改为 6.0。若点击位置不准，检查 `ray_from_window_pixel` 的坐标换算和 [picking.rs](../src/render/picking.rs) 的 `pick`，它返回射线正向距离最近的碰撞体。

## 光照与材质

### 保存默认灯光

先在左上角面板试出喜欢的效果，再到 [render/mod.rs](../src/render/mod.rs) 搜索 `impl Default for KeyLight`。默认 `azimuth_deg: -42.0` 与面板显示的 318° 等价，`intensity: 1.0` 对应 100%。例如设置为方位 45°、强度 125%，替换 `Self` 内的两行。

```rust
azimuth_deg: 45.0,
intensity: 1.25,
```

重新运行后按 `L` 也会恢复这组新值。`u_light` 的前三个分量为 `(sin θ, 1.1, cos θ)`，其中 1.1 控制垂直分量。要改键盘步长，在 [main.rs](../src/main.rs) 搜索 `Key::Left` 和 `Key::Up`，同步改对向按键。若改亮度范围，同时核对 `KeyLight::adjust`、`set_light_slider` 和 [sidebar.rs](../src/render/sidebar.rs) 中的 `light_panel`，以免键盘、滑杆与显示值不一致。

### 改颜色、反光与折射

[scene.rs](../src/render/scene.rs) 中的颜色按 `[R, G, B, Alpha]` 排列，各分量通常取 0–1。Alpha 增大通常会提高当前颜色的混合权重。最终效果还受着色器、光照和叠加层数影响。

| 搜索词 | 默认值 | 修改示例 |
| --- | --- | --- |
| `FLASK_GLASS_COLOR` | `[0.56, 0.65, 0.70, 0.012]` | 将最后一项改为 0.05，瓶壁更明显。检查能否看清气泡 |
| `FLASK_LIQUID_COLOR` | `[0.56, 0.75, 0.82, 0.45]` | 将最后一项调到 0.60，观察液体侧壁。液面另由 `liquid_surface` 着色 |
| `MARBLE_COLOR`、`STOPPER_COLOR` | `[0.92, 0.89, 0.82, 1.0]`、`[0.10, 0.10, 0.11, 1.0]` | 调前三项改变大理石、橡胶塞的颜色 |
| `SHADOW_COLOR` | `[0.0, 0.0, 0.0, 0.20]` | 最后一项改为 0.12，接触阴影变浅 |
| `limewater_color` | `clear = [0.62, 0.78, 0.82, 0.32]`，`milky = [0.90, 0.92, 0.88, 0.72]` | 把 `milky` 末项改为 0.85，终态更不透明。初态仍由 `clear` 控制 |

[scene.frag](../src/render/shaders/scene.frag) 中先定位函数，再改对应表达式，避免全局替换相同数字。

| 函数 | 具体调法 | 对比位置 |
| --- | --- | --- |
| `shade_beaker` | 将 `0.017 * size.y` 改为 `0.008 * size.y` | 透过烧杯看导管，折射偏移变小 |
| `shade_flask` | 将 `0.34 * strip` 改为 `0.20 * strip`，保留 `0.34 * grazing` | 亮带减弱，边缘项保持不变 |
| `amber_glass` | 将吸收系数 `vec3(0.59,1.32,3.85)` 中的 1.32 调至 1.65 | 绿色透过量减少，试剂瓶更偏红。使用屏幕纹理时，瓶身颜色主要由该函数决定 |
| `window_glint` | 调用处的乘数控制窗框反光权重，例如 `amber_glass` 中的 0.31 | 旋转视角检查亮带，不要让高光盖过标签 |

## 水流与气泡

**连续液柱**由 `scene.rs` 的 `add_stream` 生成。`stream_x` 让水流下落 26 mm 后与漏斗管轴对齐。要改变水流粗细，查看 `profile` 的半径表达式 `1.33 + 0.78 × exp(−drop / 10)`。只把 0.78 改为 1.0 会让瓶口附近的水流更粗，管内半径基本不变。

**液流粒子**在 [particles/mod.rs](../src/particles/mod.rs) 更新，负责可见的流动细节。改变粒子数不会改变加入量，也不会直接改变连续液柱的宽度。

| 搜索词 | 默认值 | 调整效果 |
| --- | --- | --- |
| `DEFAULT_RATE_PER_SECOND` | 240 个/秒 | 改为 120，液柱上的亮点变稀 |
| `DEFAULT_LIFETIME` | 350 ms | 缩短后粒子更早淡出 |
| `DEFAULT_CAPACITY` | 2048 个 | 同时存活的上限。未达到上限时调大不会增加生成量 |
| `DEFAULT_SPEED_MM_PER_SECOND` | 320 mm/s | 提高初速度，粒子向下移动更快 |
| `DEFAULT_GRAVITY_MM_PER_SECOND_SQUARED` | 500 mm/s² | 增大模拟加速度，粒子下落时加速更明显 |

**产气与波纹**在 [bubbles.rs](../src/render/bubbles.rs) 的 `BubbleSystem::update` 中更新。先决定生成数量，再决定出现在哪个容器。

| 想调整的效果 | 搜索位置与默认值 | 修改方法 |
| --- | --- | --- |
| 两边气泡都更多 | `FLASK_RATE_PER_SECOND = 22.0`，`BEAKER_RATE_PER_SECOND = 12.0` | 两者相加得到每秒 34 个的生成预算。改为 44.0 和 24.0，预算翻倍 |
| 让更多气泡出现在烧杯 | `let from_flask = self.random() < 0.65` | 将此处 0.65 改为 0.40，分给烧杯的概率由 35% 增至 60%。总预算不变 |
| 增加存活上限 | `MAX_BUBBLES = 96` | 限制两个容器中同时存活的总数。只有达到上限时才影响画面 |
| 调整气泡半径 | `0.65 + self.random().powi(2) * 1.75` | 锥形瓶半径约 0.65–2.40 mm。减小 1.75 会压低大气泡的尺寸，也会影响速度 |
| 调整上浮速度 | `speed: 16.0 + radius * 10.0` | 将 16.0 改为 24.0，每个气泡的上浮速度增加 8 mm/s，停留时间缩短 |
| 延长波纹 | `hit[2] > 0.38` 与 `scene.frag` 的 `smoothstep(0.0,0.38,hit.z)` | 两处都改为 0.55，使 CPU 回收时间与着色器淡出时间一致。每个容器只保留最近 8 次撞击，旧记录可能提前被覆盖 |

## 恢复与排查

- **恢复源码**　在 VS Code 中撤销本次编辑，或按表中默认值改回。若原先已有个人修改，以改动前的值为准。保存后重新编译。`R` 和 `L` 都不会改写文件。
- **改完没效果**　确认终端所在目录含 `Cargo.toml`，文件已经保存，运行的是刚编译的版本。`cargo run` 默认生成 Debug 版，手动打开 `target/release` 下的程序时需先构建 Release 版。
- **画面与点击区域错位**　先检查器材坐标和尺寸，再核对 `equipment_colliders`。试剂瓶的动态碰撞体在 `Renderer::pick_equipment` 中更新。
- **核对改动**　在仓库根目录运行下面两条命令。第一条只查看已跟踪文件相对当前提交的差异。第二条运行测试。部分测试依据默认参数断言，临时改值后应先核对失败原因，再恢复原值复测。

```sh
git diff HEAD -- src
cargo test --release --locked --no-default-features
```

更多资料见 [设计说明与 UML](design.md) 和 [交互验收与测试](interaction-mvp.md)。
