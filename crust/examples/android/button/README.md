# Button CRust on Android

안드로이드의 위젯으로 만든 화면입니다. 글 두 줄과 버튼 두 개를 `src/button.crs`가 만들고, 클릭도 그 파일이 받습니다.
자바는 바뀌지 않는 받침 클래스 둘(합쳐서 30줄쯤)뿐입니다.

A screen made of Android's own widgets: two lines of text and two buttons, built by `src/button.crs`, which
answers the clicks too. The only Java is two small classes that never change (about 30 lines together).

## 어떻게 동작하나 · How it works

- `java/dev/crust/Main.java`: 안드로이드가 들어오는 문입니다. 라이브러리를 부르고 `created()`를 호출합니다.
- `created`(CRust)가 다리(JNI)를 건너 `LinearLayout`, `TextView`, `Button`을 만들고 `setContentView`로 올립니다.
- `java/dev/crust/Click.java`: 안드로이드는 클릭을 자바 객체로 받습니다. 이 클래스가 받은 클릭을 번호와 함께
  `clicked`(CRust)로 넘깁니다.
- `clicked`가 횟수를 세고 글을 바꿉니다. 글 위젯은 전역 참조로 쥐고 있습니다.

- `java/dev/crust/Main.java` is the door Android comes in by: it loads the library and calls `created()`.
- `created` (CRust) goes across the bridge (JNI), makes a `LinearLayout`, `TextView`s and `Button`s, and puts
  them up with `setContentView`.
- `java/dev/crust/Click.java`: Android wants a Java object to take a click. This class passes each click on to
  `clicked` (CRust) with the number it was made with.
- `clicked` counts and changes the text. The text widget is held by a global reference.

## 빌드 · Build

`../hello`에 필요한 것에 더해 JDK가 필요합니다(`javac`, 그리고 SDK의 `d8`) · besides what `../hello` needs,
a JDK (`javac`, and the SDK's `d8`):

```
bash build.sh            # build/button-crust.apk (x86_64 + arm64, 약 430 KB)
bash build.sh install    # adb 가 보는 기기나 에뮬레이터에 설치하고 실행 · install and start
```

## 확인한 것 · Checked

실제 폰(POCO F3, arm64, Android 13)에서 화면이 뜨고 버튼이 눌립니다 (2026-12-20). 화면을 만드는 데 약 100 ms(첫
실행, 클래스 찾기 포함), 클릭 한 번에 답하는 데 약 0.6 ms 걸렸습니다.

On a real phone (POCO F3, arm64, Android 13) the screen shows and the buttons answer (2026-12-20): about 100 ms
to build the screen (first run, with the class lookups), about 0.6 ms to answer a click.

## 다음 · Next

클래스 이름과 시그니처 문자열(`"(Ljava/lang/CharSequence;)V"`)을 아직 손으로 적습니다. 이 모양을 `android.jar`에서
찍어 내는 생성기가 다음입니다: `button.setText("…")`처럼 쓰면 뒤에서 이 호출로 풀리게.

The class names and the signature strings are still written by hand. Next is the generator that writes this
shape out from `android.jar`, so that `button.setText("…")` comes down to these calls.
