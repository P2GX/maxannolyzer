# Installation

Download the installer for your system from the
[releases page](https://github.com/P2GX/maxannolyzer/releases).

| System | File |
|---|---|
| macOS (Apple Silicon) | `maxannolyzer_<version>_aarch64.dmg` |
| Windows | `maxannolyzer_<version>_x64-setup.exe` |
| Debian, Ubuntu | `maxannolyzer_<version>_amd64.deb` |
| Fedora, openSUSE | `maxannolyzer-<version>-1.x86_64.rpm` |

On a Mac with an Intel processor, [build from source](developers.md).

## macOS

Open the `.dmg` file and drag the app into the Applications folder.

If the release is not notarized by Apple, macOS refuses to open the app and may say that it is
damaged. Only if you downloaded it from the releases page above, remove the download flag:

```bash
xattr -cr /Applications/maxannolyzer.app
```

## Windows

Run the installer. If SmartScreen appears, choose **More info** and then **Run anyway**.

## Linux

```bash
sudo apt install ./maxannolyzer_<version>_amd64.deb
```

```bash
sudo dnf install ./maxannolyzer-<version>-1.x86_64.rpm
```
