# 构建 darktable 5.8.0 桥接程序

环境为 Windows x64、Visual Studio 2022 的 C++ 桌面开发工具和 Windows SDK。使用 **x64 Developer PowerShell**，进入包含 `bridge` 的上级目录。以下命令将结果写入独立子目录，原有程序保持不变。

```powershell
New-Item -ItemType Directory -Path bridge-out -ErrorAction Stop
cl /nologo /std:c11 /LD /W3 /O2 /MT /utf-8 /Fobridge-out/ /Febridge-out/ccre-snapshot.dll bridge/snapshot.c bridge/live.c /link /IMPLIB:bridge-out/ccre-snapshot.lib /INCREMENTAL:NO
if ($LASTEXITCODE) { throw 'Snapshot bridge build failed.' }
cl /nologo /std:c11 /W3 /O2 /MT /utf-8 /Fobridge-out/ /Febridge-out/ccre-preview.exe bridge/preview.c /link /INCREMENTAL:NO
if ($LASTEXITCODE) { throw 'Preview bridge build failed.' }
Copy-Item -LiteralPath bridge/ccre.lua -Destination bridge-out/
```

将生成的 `ccre-snapshot.dll`、`ccre-preview.exe` 和 `ccre.lua` 与 `CCRE.exe` 放在同一目录。桥接使用对应版本的 darktable 结构布局，不支持混用其他版本。构建完整桌面程序需要从项目仓库取得全部源码，在仓库根目录运行 `.\tools\build.ps1 -Test`。

桥接源码和 Lua 脚本采用 [GPL-3.0-or-later](COPYING.txt)。
