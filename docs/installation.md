# Installation

Download the installer for your system from the
[releases page](https://github.com/P2GX/maxodx-curator/releases).

| System | File |
|---|---|
| macOS (Apple Silicon) | `MaxoDxCurator_<version>_aarch64.dmg` |
| Windows | `MaxoDxCurator_<version>_x64-setup.exe` |
| Debian, Ubuntu | `MaxoDxCurator_<version>_amd64.deb` |
| Fedora, openSUSE | `MaxoDxCurator-<version>-1.x86_64.rpm` |

On a Mac with an Intel processor, [build from source](developers.md).

## macOS

Open the `.dmg` file and drag the app into the Applications folder.

If the release is not notarized by Apple, macOS refuses to open the app and may say that it is
damaged. Only if you downloaded it from the releases page above, remove the download flag:

```bash
xattr -cr /Applications/MaxoDxCurator.app
```

## Windows

Run the installer. If SmartScreen appears, choose **More info** and then **Run anyway**.

## Linux

```bash
sudo apt install ./MaxoDxCurator_<version>_amd64.deb
```

```bash
sudo dnf install ./MaxoDxCurator-<version>-1.x86_64.rpm
```
