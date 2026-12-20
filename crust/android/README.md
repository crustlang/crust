# crust/android

안드로이드 SDK의 클래스를 CRust 타입으로 찍어 낸 것입니다. 앱은 안드로이드 문서에 나오는 대로 씁니다.
Kotlin도, 앱이 쓴 Java도 없습니다.

The classes of the Android SDK written out as CRust types. An app writes what Android's own documents write,
with no Kotlin and no Java of its own.

```c
Button button = Button::new(&activity);

button.setText("눌러 보세요");
button.setOnClickListener(&View_OnClickListener::new(move (&View _view) -> {
    Toast::makeText(&shown_on, "CRust 에서 보낸 토스트", Toast::LENGTH_SHORT).show();
}));
layout.addView(&button);
```

예제 · examples: [`widgets`](../examples/android/widgets) (화면 하나 · one screen),
[`showcase`](../examples/android/showcase) (아래의 전부 · everything below),
[`recycler`](../examples/android/recycler) (androidx: RecyclerView, CardView)

문서 · document: [자바 클래스 상속과 콜백 인터페이스를 CRust 로 쓰는 법](docs/classes-and-callbacks.md) (한국어 · in Korean)

## 들어 있는 것 · What is here

| | |
|---|---|
| `generate.mjs` | `android.jar`를 읽어 `src/`에 CRust를 찍어 냅니다. 자바 없이 zip과 클래스 파일을 직접 읽습니다 · reads `android.jar` and writes CRust into `src/`; it reads the zip and the class files itself, with no Java |
| `src/jni.crs` | 자바로 가는 다리(JNI). 찍어 낸 클래스들이 부릅니다 · the bridge to Java (JNI), called by the classes written out |
| `java/dev/crust/Main.java` | 안드로이드가 들어오는 문. 어느 앱이든 같습니다 · the door Android comes in by, the same for every app |
| `java/dev/crust/Handler.java` | CRust가 답하는 자바 인터페이스를 대신 섭니다. 어느 앱이든 같습니다 · stands in for any Java interface that CRust answers, the same for every app |
| `fetch.mjs` | 구글과 메이븐 저장소에서 라이브러리(`.aar`, `.jar`)를, 그것이 필요로 하는 것과 함께 받아 옵니다 · brings libraries down from Google's and Maven's stores, with what they need |
| `build.sh` | 위의 것들을 라이브러리 `sdk`와 `classes.dex`로 만듭니다 (SDK 하나에 한 번, 7분쯤) · builds these into the library `sdk` and `classes.dex` (once for an SDK, about 7 minutes) |

찍어 낸 양 (android-37) · what is written out: 클래스 6,435개(230개는 타입 매개변수가 있음), 메서드 58,105개, 상수 26,651개, 필드 5,937개,
CRust가 답할 수 있는 인터페이스 963개 · 6,435 classes, 58,105 methods, 26,651 constants, 5,937 fields, 963 interfaces that
CRust can answer. 앱에는 쓴 것만 들어갑니다: `showcase`의 APK는 754 KB입니다 · only what an app uses goes into it:
the `showcase` .apk is 754 KB.

## 자바가 CRust 로 옮겨지는 규칙 · How Java comes over

| 자바 · Java | CRust |
|---|---|
| `android.widget.Button` | `sdk::android::widget::Button` |
| 클래스 안의 클래스 `View.OnClickListener` · a class inside a class | `View_OnClickListener` |
| `new Button(context)` | `Button::new(&context)` |
| `button.setText("…")` | `button.setText("…")` |
| `Toast.makeText(…)` (static) | `Toast::makeText(…)` |
| `LinearLayout.VERTICAL` (상수 · constant) | `LinearLayout::VERTICAL` |
| `params.width`, `params.width = 8` (필드 · field) | `params.width()`, `params.set_width(8)` |
| `Build.MODEL` (상수가 아닌 static 필드 · a static field that is no constant) | `Build::MODEL()` |
| 상속: `Button`은 `TextView`이고 `View`다 · a `Button` is a `TextView` and a `View` | 그대로 통합니다: `layout.addView(&button)` · read through, with no word |
| `(Button) view`, `view instanceof Button` | `view.cast::<Button>()`, `view.is_a::<Button>()` |
| `String`, `CharSequence` 인자 · as a parameter | `&str` |
| `String` 반환 · given back | `String` |
| `int[]` 인자 · as a parameter | `&mut [i32]` (자바가 써 넣은 것이 돌아옵니다 · what Java writes into it comes back) |
| `String[]`, `View[]` 인자 · as a parameter | `&[&str]`, `&[&View]` |
| 배열 반환 · an array given back | `Vec<i32>`, `Vec<String>`, `Vec<View>` |
| `null` | `Button::null()`, `x.is_null()` |
| `int[][]`, `int[][][]` … | 넘길 때는 CRust에 있는 그대로: 자체 배열(`i32 grid[3][2]`), `Vec`의 `Vec`, 슬라이스의 슬라이스. 받을 때는 `Vec<Vec<i32>>` · handed over as CRust has it: its own arrays, Vecs of Vecs, slices of slices; given back as Vecs of Vecs |
| `List<String>`, `Map<K, V>` (타입 매개변수 · type parameters) | 그대로: `ArrayList<JavaString> words`, `words.get(0)`은 문자열. 안 쓰면 `Object`입니다(`List`는 `List<Object>`) · kept: what comes out is a string; with none written it means `Object` |
| `Collection<?>`, `List<? extends E>` (와일드카드 · wildcards) | 어떤 타입 인자든 받습니다: `Greeter::count(&words)` · takes any type argument |
| `<T> void sort(List<T>, Comparator<T>)` | `Collections::sort_List_Comparator(&list, &comparator)`: `T`는 인자에서 정해집니다 · `T` comes from the arguments |
| Java 문자열 객체 (리스트에 넣을 때) · a Java string as an object | `String::from_text("…")` |
| 다른 jar의 클래스 · classes of another jar | `generate.mjs --bind` → 앱의 `mod bound;` · the app's `mod bound;` |
| `androidx` 같은 라이브러리(`.aar`: 클래스와 리소스) · a library with classes and resources | `fetch.mjs`로 받고, 리소스는 `aapt2`로 APK에, 클래스는 `--bind`로: [`recycler`](../examples/android/recycler) 예제의 `build.sh` · brought down with `fetch.mjs`, resources into the .apk, classes bound |
| 메서드 하나짜리 인터페이스 · an interface with one method | 클로저: `View_OnClickListener::new((&View v) -> { … })`, 값을 돌려주는 것도 · a closure, also one that gives a value back |
| 배열을 받거나 돌려주는 콜백 · a callback that takes or gives back arrays | 받을 때 `&[i32]`, `&[Vec<i32>]`; 돌려줄 때 `Vec<i32>`, `Vec<Vec<i32>>` |
| 메서드가 여럿인 인터페이스 · an interface with several | `TextWatcher_Methods`를 채운 타입: `TextWatcher::implement(mine)`. 채우지 않은 메서드는 아무것도 하지 않습니다 · a type that fills in `TextWatcher_Methods`; a method left out does nothing |
| 클래스 상속과 `@Override` · a class extended | `generate.mjs --extend android/view/View:onDraw,onTouchEvent` → `View_Over`를 채운 타입으로 `View_Crust::new(mine, &context)`; `super.onDraw(c)`는 `this.above_onDraw(c)` |
| `try { … } catch (Exception e)` | `jni::attempt(() -> { … })` → `Ok(값)` / `Err(예외)`, `problem.getMessage()` |
| 다른 스레드 · another thread | `std::thread::spawn`; 스레드로 넘길 값은 `jni::share(&label)` · what goes to the thread is `jni::share(&label)` |
| `onResume`, `onPause`, `onActivityResult`, `onRequestPermissionsResult` … | `jni::on_activity((&str what, &[jni::Raw] args) -> { … })` |
| 매니페스트에 적는 서비스, 리시버 (안드로이드가 만드는 객체) · a service or a receiver named in the manifest | `--extend android/app/Service:onStartCommand,onBind` → `Service_Crust::made_by_android((&Service_Crust s) -> { … })`, 앱의 `crust_android_load()`에서 부릅니다 · called from the app's `crust_android_load()` |
| 통신 · the network | 안드로이드의 클래스(`HttpURLConnection` …)도, Rust 표준 라이브러리(`std::net`)도 그대로 됩니다. 매니페스트에 `INTERNET` 권한 · Android's classes and the Rust standard library both work; the manifest names the `INTERNET` permission |

**이름이 같은 메서드 · methods that share a name.** 자바는 `setText(CharSequence)`와 `setText(int)`를 함께 둘 수 있고,
CRust는 이름 하나에 함수 하나입니다. 순서대로 따져서 하나가 이름을 그대로 갖고, 나머지는 매개변수 타입이 이름 뒤에
붙습니다(`setText_int`, `setColor_long`, `Button::new_Context_AttributeSet`):

1. 매개변수가 가장 적은 것 · the fewest parameters
2. 그중 숫자 매개변수가 가장 적은 것 (`setText("…")`가 `setText(int)`보다 먼저) · among those, the fewest numbers
3. 그중 숫자가 작은 타입인 것 (`setColor(int)`가 `setColor(long)`보다 먼저) · among those, the smaller numbers

그래도 가려지지 않으면 모두 타입이 붙습니다 · when that still leaves a tie, every one of them gets its types.

**참조 · references.** 호출이 돌려준 객체는 값이 사라질 때 놓입니다. 이 호출이 끝난 뒤에도 쓸 것(클릭 때 바꿀 글 등)은
`keep()`으로 쥡니다: `TextView label = made.keep();`

An object a call gave back is let go of when its value goes away. What is needed after this call returns (a text
to change at a click) is held with `keep()`.

**예외 · exceptions.** `attempt` 밖에서 자바가 던진 예외는 로그(`adb logcat -s crust`)에 쓰고 지우며, 그 호출은 0을 돌려줍니다.
`attempt` 안에서는 첫 예외 뒤의 자바 호출을 건너뛰고 `Err`로 나옵니다.

Outside `attempt` an exception Java throws is written to the log and cleared, and the call gives zero back. Inside
it the Java calls after the first exception are passed over, and it comes out as `Err`.

## 아직 없는 것 · Not there yet

- 라이브러리를 쓰는 앱에서 안 쓰는 코드를 덜어내지 않고, 라이브러리의 매니페스트를 앱의 것에 합치지 않습니다
  ([`recycler`](../examples/android/recycler)) · in an app that uses libraries, nothing takes the unused code out,
  and the libraries' manifests are not merged into the app's
- 인터페이스의 기본 메서드를 자바가 쓴 대로 돌리는 것은 안드로이드 13(API 33)부터입니다. 그 전에는 0을 돌려줍니다 ·
  a default method runs as Java wrote it from Android 13 on; before that it gives zero back
- 자기 타입 매개변수를 가진 인터페이스 메서드에 CRust가 답할 때, 그 타입은 지워진 채로 옵니다(자바가 실행 중에 알려
  주지 않습니다) · when CRust answers an interface method that has type parameters of its own, those come as the
  classes they come down to: Java does not tell them at run time
- 고쳐 쓴 메서드 안에서 위 클래스를 불렀는데(`above_…`) 그것이 같은 객체의 다른 고쳐 쓴 메서드로 돌아오면, 그 호출은
  위 클래스가 답합니다 (한 객체의 답은 한 번에 하나만 돕니다) · when an overridden method calls the class above and that
  comes back to another overridden method of the same object, the class above answers it
- 줄 길이가 다른 배열의 배열을 리터럴 한 줄로 바로 넘길 수는 없습니다. 타입을 적은 변수로 먼저 받습니다
  (`&[i32] rows[3] = […]`) · rows of different lengths cannot be handed over as one literal; they go into a typed
  name first

## 확인한 것 · Checked

2026-12-20, 실제 폰(POCO F3, Android 13) · on a real phone: `showcase`가 위 표의 줄마다 하나씩 씁니다 · `showcase` uses each
line of the table above. 찍어 낸 전체가 경고 없이 컴파일됩니다 · everything written out compiles with no warning.
