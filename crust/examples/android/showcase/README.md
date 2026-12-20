# Showcase CRust on Android

`crust/android`의 부분마다 하나씩 쓰는 앱입니다. 되는 것을 되는 모습으로 보이려고 만들었습니다.
`src/showcase.crs` 한 파일이고, 앱이 쓴 Java는 없습니다.

One app that uses each part of `crust/android`, so that what works is seen working. It is one file,
`src/showcase.crs`, with no Java of the app's own.

| 화면의 부분 · part of the screen | 보이는 것 · what it shows |
|---|---|
| 스스로 확인한 것 | 상수가 아닌 필드(`Build::MODEL()`), 배열 반환, 자바가 답을 써 넣는 배열, 값으로 받는 예외(`jni::attempt`), 인터페이스의 연쇄(설정 저장) · fields that are no constants, an array given back, an array Java writes into, an exception as a value, interfaces that give interfaces back |
| 클로저 리스너 | 클릭, 그리고 값을 돌려주는 길게 누르기 · a click, and a long click that gives a value back |
| TextWatcher | 메서드 셋 가운데 하나만 채운 타입 · a type that fills in one method of three |
| SeekBar → ProgressBar | 수와 불리언이 오는 리스너 · a listener that gets numbers and a flag |
| 다른 위젯들 | 체크 상자, 스위치 · a check box, a switch |
| 우리가 그리는 뷰 | 자바 클래스 상속: `onDraw`, `onTouchEvent`; 필드로 정한 배치(`set_topMargin`) · a Java class with CRust above it; layout set through fields |
| 스레드 | `std::thread::spawn`으로 계산하고 화면 스레드로 결과를 넘김 · work on a thread of our own, its result handed back to the screen |
| 대화 상자 | 문자열 배열, 토스트, 다른 앱 열기(`Intent`) · an array of strings, a toast, another app opened |
| 통신 | 표준 라이브러리 소켓(`std::net`)과 안드로이드의 HTTPS(`HttpURLConnection`), 우리 스레드에서 · the standard library's socket and Android's HTTPS, on a thread of our own |
| 권한과 알림 | 권한을 묻고(`requestPermissions`), 답이 오면 알림을 올림 · a permission asked for, and a notification when the answer comes |
| 방송 수신과 센서 | 배터리 방송을 받는 리시버(상속), 가속도 센서(필드로 오는 배열) · a receiver of our own for the battery broadcast, the accelerometer (an array that is a field) |
| 서비스 | 안드로이드가 직접 만드는 클래스에 CRust가 답함(`made_by_android`) · a class Android itself makes, answered by CRust |
| 타입 매개변수 | `ArrayList<JavaString>`: 꺼낸 것이 바로 문자열, 우리 `Comparator<JavaString>`로 정렬 · what comes out of the list is a string; sorted by a comparator of ours |
| 다른 jar | 앱이 들고 다니는 자바 라이브러리(`lib/`)를 묶어 부름(`--bind`), 배열의 배열(CRust 자체 배열 그대로, 세 겹까지), 인터페이스의 기본 메서드 · a Java library the app brings along, bound and called; arrays of arrays; a default method of an interface |
| Application, ContentProvider | 안드로이드가 가장 먼저 만드는 두 클래스에 답하고, 앱이 자기 프로바이더에 물어 답을 받음 · the two classes Android makes first, answered; the app asks its own provider |
| 카메라, 클립보드, 진동 | 다른 앱을 띄워 결과(사진)를 돌려받음, 복사하고 다시 읽음 · another app started and its result (a picture) taken back; copied and read again |
| 카메라 직접 제어, 위치, 블루투스 | 한꺼번에 물은 권한 셋의 답을 받아, Camera2 미리보기(추상 클래스 둘을 상속), 마지막 위치, 블루투스 상태 · three permissions asked for at once; a Camera2 preview (two abstract classes extended), the last place, the state of Bluetooth |
| 화면에 일어나는 일 | resume, pause 세기 · counting resume and pause |

## 빌드 · Build

```
bash build.sh            # build/showcase-crust.apk (x86_64 + arm64, 754 KB)
bash build.sh install    # adb 가 보는 기기나 에뮬레이터에 설치하고 실행 · install and start
```

앱에 직접 그리는 뷰가 있어서, `build.sh`가 `android.view.View`, `BroadcastReceiver`, `Service` 아래에 서는 자바 클래스를 먼저 찍어 냅니다
(`generate.mjs --extend android/view/View:onDraw,onTouchEvent …`). `crust/android`를 처음 빌드할 때는 7분쯤 걸립니다.

The app has a view of its own, so `build.sh` first writes out the Java class that stands below
`android.view.View`. The first build of `crust/android` takes about 7 minutes.

## 확인한 것 · Checked

2026-12-20, 실제 폰(POCO F3, arm64, Android 13)에서 표의 줄마다 손으로 해 보고 로그(`adb logcat -s crust`)로 확인했습니다:
스스로 확인하는 여섯 줄, 클릭과 길게 누르기, 한글 입력(조합 중인 글자까지), 슬라이더와 막대, 체크 상자와 스위치,
점이 찍히는 판, 다른 스레드의 계산(3,000,000 아래 소수 216,816개, 1.1초), 대화 상자의 선택, resume과 pause.
통신(두 방법 모두 200), 권한을 받은 뒤의 알림, 배터리 방송, 가속도 센서, 서비스의 시작 요청도 같은 날 같은 폰에서
확인했습니다. 다른 jar의 클래스, 배열의 배열, 기본 메서드(앱의 인터페이스와 `java.util.Comparator`), Application,
콘텐츠 프로바이더, 카메라가 돌려준 사진, 클립보드와 진동, 스크롤 안에서 끊기지 않는 그리기도 같은 날 확인했습니다.
타입 매개변수(`ArrayList<JavaString>`), 세 겹 배열, 배열을 돌려주는 콜백, 와일드카드 인자, Camera2 미리보기(카메라 2대
가운데 첫째), 블루투스 상태도 같은 날 확인했습니다. 위치는 호출은 됐고 그 폰에 마지막으로 알려진 위치가 없었습니다.
"다른 앱 열기" 버튼(브라우저)은 로그를 남기지 않아서, 손으로 눌러 본 것으로 확인했습니다.

On a real phone, each line of the table was tried by hand and checked in the log. The "open another app" button
writes nothing to the log: it was checked by pressing it.

매니페스트의 `android:configChanges`에 설정 변경을 모두 적었습니다. 화면을 코드로 만드는 앱은 설정이 바뀔 때
안드로이드가 화면을 새로 만들면 상태를 잃기 때문입니다.

The manifest names every configuration change in `android:configChanges`: an app that builds its screen in code
loses its state when Android makes the screen anew.
