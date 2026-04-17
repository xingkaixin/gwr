# gwr - Gemini Watermark Remover

移除 Gemini 生成图片右下角水印的命令行工具。

## 安装

```bash
cargo build --release
```

编译产物位于 `target/release/gwr`。

## 用法

```bash
gwr [PATH]...
```

### 参数类型

| 类型 | 示例 | 说明 |
|------|------|------|
| 文件 | `gwr a.png b.jpg` | 逐个处理指定图片 |
| 目录 | `gwr .` `gwr ~/Downloads` | 递归遍历目录内所有支持的图片 |
| Glob | `gwr *.png` | 由工具自行展开 glob 模式 |
| 混合 | `gwr ~/pics/ a.png *.jpg` | 依次处理各类参数 |

### 选项

- `--overwrite`：强制覆盖已存在的输出文件

### 输出规则

- 输出文件名在原文件名后追加 `_gwr` 后缀
- 示例：`a.png` → `a_gwr.png`
- 若输出文件已存在，默认跳过并打印警告

### 支持的图片格式

- PNG
- JPEG / JPG
- WebP
- BMP
- TIFF

## 算法说明

水印公式：`watermarked = α × logo + (1 - α) × original`

移除公式：`original = (watermarked - α × logo) / (1 - α)`

其中 `logo = 255`（白色），alpha 值通过预计算的 Gemini logo alpha map 获取。

### 水印尺寸规则

| 图片尺寸条件 | 水印大小 | 右边距 | 底边距 |
|------------|---------|--------|--------|
| width > 1024 AND height > 1024 | 96×96 | 64px | 64px |
| 其他 | 48×48 | 32px | 32px |

## License

MIT
