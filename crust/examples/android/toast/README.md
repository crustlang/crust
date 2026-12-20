# Toast CRust on Android

CRust에서 자바로 건너가는 첫 호출입니다. 안드로이드의 토스트(화면 아래에 잠깐 뜨는 알림)를 띄웁니다.
우리가 쓴 자바 코드는 한 줄도 없습니다. `src/toast.crs` 한 파일이 전부입니다.

The first call from CRust across to Java: it shows an Android toast. There is no Java code of our own:
`src/toast.crs` is all of it.

## 어떻게 동작하나 · How it works

- 안드로이드의 `NativeActivity`가 `libtoast_crust.so`를 불러 `ANativeActivity_onCreate`를 호출합니다. 이때 자바 쪽으로
  가는 손잡이(`JNIEnv`)와 액티비티 객체를 넘겨줍니다.
- `JNIEnv`는 함수 포인터 테이블입니다. 앱은 그 테이블의 칸을 골라 부릅니다: 클래스 찾기, 메서드 찾기, 호출.
- `Toast.makeText(activity, text, Toast.LENGTH_LONG).show()`를 그렇게 부릅니다.
- 다리를 한 번 건너는 시간도 잽니다. 결과는 토스트와 로그(`adb logcat -s crust`)에 나옵니다.

- Android's `NativeActivity` loads `libtoast_crust.so` and calls `ANativeActivity_onCreate` in it, handing over the
  way into Java (`JNIEnv`) and the activity object.
- `JNIEnv` is a table of function pointers. The app picks slots of it and calls them: find a class, find a method,
  call it.
- `Toast.makeText(activity, text, Toast.LENGTH_LONG).show()` is called that way.
- The app also times the bridge. The numbers come out in the toast and in the log (`adb logcat -s crust`).

## 파일 읽는 순서 · Reading the file

| 부분 · part | 내용 · what |
|---|---|
| 1 | 안드로이드가 주는 것: `JNIEnv`, 액티비티, 테이블의 칸 번호 · what Android gives: `JNIEnv`, the activity, the slots of the table |
| 2 | 다리: JNI 호출마다 평범한 함수 하나 · the bridge: one plain function for each JNI call |
| 3 | 앱: 시간 재기, 토스트 · the app: the timing and the toast |

## 빌드 · Build

`../hello`와 같습니다 · the same as `../hello`:

```
bash build.sh            # build/toast-crust.apk (x86_64 + arm64)
bash build.sh install    # adb 가 보는 기기나 에뮬레이터에 설치하고 실행 · install and start
```

## 확인한 것 · Checked

에뮬레이터(x86_64, Android 17)에서 토스트가 뜨고, 다리 비용은 이렇게 나왔습니다 (2026-12-20, 10만 번 평균):

On the emulator (x86_64, Android 17) the toast shows, and the bridge cost this much (2026-12-20, mean of 100,000):

| | |
|---|---|
| 자바 메서드 한 번 호출 (`System.nanoTime()`) · one call into Java | 80–130 ns |
| 짧은 문자열 하나 넘기고 놓기 · one short string handed over and let go | 130–170 ns |

화면이 60Hz일 때 한 프레임은 약 16,000,000 ns입니다. 한 프레임에 호출 1,000번을 해도 0.1 ms쯤입니다.

At 60 Hz a frame is about 16,000,000 ns: a thousand calls in one frame take about 0.1 ms.

## 다음 · Next

지금은 칸 번호와 시그니처 문자열을 손으로 적었습니다. 다음은 버튼과 클릭 콜백이고, 그다음은 이 모양을
`android.jar`에서 찍어 내는 생성기입니다.

The slot numbers and the signature strings are written by hand here. Next come a button and its click callback,
and then a generator that writes this shape out from `android.jar`.

실제 폰(POCO F3, arm64, Android 13)에서도 같은 APK 로 토스트가 뜹니다 (2026-12-20): 호출 160–175 ns, 문자열 125–140 ns.

On a real phone (POCO F3, arm64, Android 13) the same .apk shows the toast (2026-12-20): 160–175 ns a call,
125–140 ns a string.
