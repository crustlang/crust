# Hello CRust on Android

화면이 있는 안드로이드 앱입니다. Java도, Gradle도, 외부 라이브러리도 없습니다. `src/hello.crs` 한 파일이 전부입니다.

An Android app with a screen. No Java, no Gradle and no outside library: `src/hello.crs` is all of it.

![Hello CRust](hello.png)

## 어떻게 동작하나 · How it works

- 안드로이드의 `NativeActivity`가 `libhello_crust.so`를 불러 `ANativeActivity_onCreate`를 호출합니다.
- 앱은 창의 픽셀 버퍼를 잠그고 직접 칠합니다. 배경색을 채우고, 파일 안에 들어 있는 5×7 글꼴로 글자를 찍습니다.
- 화면을 누르면 횟수가 하나 늘고 배경색이 바뀝니다.

- Android's `NativeActivity` loads `libhello_crust.so` and calls `ANativeActivity_onCreate` in it.
- The app locks the window's pixels and paints them itself: a colour for the back, and letters from a 5×7 font
  kept in the file.
- A tap adds one to the count and moves the back colour on.

| 부분 · Part | 내용 · What it holds |
|---|---|
| 1 | 안드로이드가 주는 것: 구조체와 C 함수 선언, 그리고 그것을 감싼 작은 함수들 · what Android gives us, and a plain function around each call |
| 2 | 화면: 픽셀 블록, 사각형, 글자, 한 줄 · the screen: pixels, a square, a letter, a line |
| 3 | 앱: 가진 것(창, 누른 횟수)과 그리는 것 · the app: what it keeps and what it paints |
| 4 | 안드로이드가 부르는 함수들 · the calls Android makes |

## 빌드 · Build

필요한 것 · Needs:

- Android SDK와 그 안의 NDK · the Android SDK with an NDK in it
- 안드로이드용 표준 라이브러리를 빌드해 둔 crust 컴파일러 · a crust compiler whose standard library was built for
  Android:

  ```
  ./x build --stage 1 library --target x86_64-unknown-linux-gnu,x86_64-linux-android,aarch64-linux-android \
      --set build.android-ndk=<ndk> \
      --set target.x86_64-linux-android.ar=<ndk bin>/llvm-ar \
      --set target.x86_64-linux-android.cc=<ndk bin>/x86_64-linux-android24-clang \
      --set target.x86_64-linux-android.linker=<ndk bin>/x86_64-linux-android24-clang \
      --set target.aarch64-linux-android.ar=<ndk bin>/llvm-ar \
      --set target.aarch64-linux-android.cc=<ndk bin>/aarch64-linux-android24-clang \
      --set target.aarch64-linux-android.linker=<ndk bin>/aarch64-linux-android24-clang
  ```

호스트 타깃(`x86_64-unknown-linux-gnu`)을 빼면 호스트용 표준 라이브러리가 사라져서 보통 프로그램이 빌드되지 않습니다.
반대로 안드로이드 타깃 없이 다시 빌드하면 안드로이드용이 사라집니다. 셋을 함께 적습니다.

Leave the host target out and the host's own standard library goes away, so plain programs stop building; build
again without the Android targets and theirs go away. Name all three together.

경로는 `build.sh` 맨 위에 있습니다 · The paths are at the top of `build.sh`.

```
bash build.sh            # build/hello-crust.apk (x86_64 + arm64, 약 420 KB)
bash build.sh install    # adb 가 보는 기기나 에뮬레이터에 설치하고 실행 · install and start
```

## 확인한 것 · Checked

- Android 17 에뮬레이터(x86_64)에서 실행, 터치와 다시 그리기 확인 · runs on the Android 17 emulator (x86_64); touch
  and repaint work
- arm64 는 빌드만 확인했고 실제 폰에서는 아직 돌려 보지 않았습니다 · arm64 builds; not yet run on a real phone
