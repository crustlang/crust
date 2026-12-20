# crust/android

안드로이드 SDK의 클래스를 CRust 타입으로 찍어 낸 것입니다. 앱은 안드로이드 문서에 나오는 대로 씁니다.

The classes of the Android SDK written out as CRust types. An app writes what Android's own documents write.

```c
Button button = Button::new(&activity);

button.setText("눌러 보세요");
button.setOnClickListener(&View_OnClickListener::new(move (&View _view) -> {
    Toast::makeText(&shown_on, "CRust 에서 보낸 토스트", Toast::LENGTH_SHORT).show();
}));
layout.addView(&button);
```

예제 · example: [`../examples/android/widgets`](../examples/android/widgets)

## 들어 있는 것 · What is here

| | |
|---|---|
| `generate.mjs` | `android.jar`를 읽어 `src/`에 CRust를 찍어 냅니다 (`android.crs`, `java.crs`, `lib.crs`) · reads `android.jar` and writes CRust into `src/` |
| `src/jni.crs` | 자바로 가는 다리(JNI). 찍어 낸 클래스들이 부릅니다 · the bridge to Java (JNI), called by the classes written out |
| `java/dev/crust/Main.java` | 안드로이드가 들어오는 문. 어느 앱이든 같습니다 · the door Android comes in by, the same for every app |
| `java/dev/crust/Handler.java` | CRust 클로저가 답하는 자바 인터페이스를 대신 섭니다 · stands in for a Java interface that a CRust closure answers |
| `build.sh` | 위의 것들을 라이브러리 `sdk`와 `classes.dex`로 만듭니다 · builds these into the library `sdk` and `classes.dex` |

## 자바가 CRust 로 옮겨지는 규칙 · How Java comes over

| 자바 · Java | CRust |
|---|---|
| `android.widget.Button` | `sdk::android::widget::Button` |
| 클래스 안의 클래스 `View.OnClickListener` · a class inside a class | `View_OnClickListener` |
| `new Button(context)` | `Button::new(&context)` |
| `button.setText("…")` | `button.setText("…")` |
| `Toast.makeText(…)` (static) | `Toast::makeText(…)` |
| `LinearLayout.VERTICAL` | `LinearLayout::VERTICAL` |
| 상속: `Button`은 `TextView`이고 `View`다 · a `Button` is a `TextView` and a `View` | 그대로 통합니다: `layout.addView(&button)` · read through, with no word |
| `String`, `CharSequence` 인자 · as a parameter | `&str` |
| `String` 반환 · given back | `String` |
| 메서드 하나짜리 리스너 · a listener with one method | 클로저로 만듭니다: `View_OnClickListener::new((&View v) -> { … })` · made from a closure |
| `null` | `Button::null()`, `x.is_null()` |

**이름이 같은 메서드 · methods that share a name.** 자바는 `setText(CharSequence)`와 `setText(int)`를 함께 둘 수 있고,
CRust는 이름 하나에 함수 하나입니다. 매개변수가 가장 적은 것이 이름을 그대로 갖고(그중에서는 숫자 매개변수가
가장 적은 것), 나머지는 매개변수 타입이 이름 뒤에 붙습니다: `setText("…")`, `setText_int(id)`,
`Button::new_Context_AttributeSet(…)`.

Java lets `setText(CharSequence)` and `setText(int)` stand together; CRust has one function to a name. The one with
the fewest parameters keeps the plain name (among those, the one with the fewest numbers), and the others get
their parameter types behind the name.

**참조 · references.** 호출이 돌려준 객체는 값이 사라질 때 놓입니다. 이 호출이 끝난 뒤에도 쓸 것(클릭 때 바꿀 글 등)은
`keep()`으로 쥡니다: `TextView label = made.keep();`

An object a call gave back is let go of when its value goes away. What is needed after this call returns (a text
to change at a click) is held with `keep()`.

## 아직 없는 것 · Not there yet

- 배열이 든 메서드(가변 인자 포함) · methods with arrays (varargs too)
- 값을 돌려주는 리스너, 메서드가 여럿인 리스너(`TextWatcher`) · listeners that give a value back or have several methods
- 필드 읽고 쓰기(`LayoutParams.width`) · reading and writing fields
- 자바 클래스를 CRust 에서 상속하기(`onDraw`를 고쳐 쓰는 뷰) · a CRust class above which a Java class stands (a view with its own `onDraw`)
- 자바 예외는 로그에 쓰고 지웁니다. 호출은 0을 돌려줍니다 · a Java exception is logged and cleared; the call gives zero back
- 지금은 패키지 11개만 찍습니다(위젯, 뷰, 앱, 콘텐츠, OS, 그래픽, 텍스트, 유틸, `java.lang`, `java.util`): 클래스 1,298개,
  메서드 14,956개. `generate.mjs` 뒤에 접두어를 적어 고릅니다 · eleven packages for now: 1,298 classes, 14,956 methods

## 확인한 것 · Checked

2026-12-20: 찍어 낸 것 전체가 경고 없이 컴파일됩니다(31초). `widgets` 예제가 실제 폰(POCO F3, Android 13)에서
화면을 띄우고, 클로저로 만든 리스너가 클릭을 받고, 토스트를 띄웁니다. APK는 443 KB입니다(쓰지 않는 클래스는
링크 때 빠집니다).

2026-12-20: everything written out compiles with no warning (31 s). The `widgets` example shows its screen on a
real phone (POCO F3, Android 13), the listeners made from closures take the clicks, and a toast shows. The .apk
is 443 KB (classes that are not used are left out at link time).
