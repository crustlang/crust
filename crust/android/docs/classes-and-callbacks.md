# 자바 클래스 상속과 콜백 인터페이스를 CRust 로 쓰는 법

안드로이드 앱에는 자바 쪽에서 우리 코드를 부르는 자리가 두 가지 있습니다.

- **콜백 인터페이스**: 버튼의 클릭 리스너처럼, 안드로이드가 "이 인터페이스를 구현한 객체를 달라"고 하는 자리
- **클래스 상속**: `Service`나 직접 그리는 `View`처럼, 안드로이드의 클래스를 상속해 메서드를 고쳐 써야 하는 자리.
  그중 `Service`, `Application`, `ContentProvider`는 객체도 안드로이드가 직접 만듭니다

CRust 에서는 둘 다 **트레이트의 메서드를 채운다**는 한 가지 형태로 씁니다. 이 문서의 코드는 모두
[`examples/android/showcase`](../../examples/android/showcase/src/showcase.crs)에 있고, 실제 폰에서 돌려 확인한 것입니다.

| 자바 | CRust |
|---|---|
| 메서드가 하나인 인터페이스 | 클로저: `View_OnClickListener::new((&View v) -> { … })` |
| 메서드가 여럿인 인터페이스 | `X_Methods` 트레이트를 채운 타입: `TextWatcher::implement(mine)` |
| 클래스 상속, 객체는 우리가 만듦 | `X_Over` 트레이트를 채운 타입: `View_Crust::new(mine, &context)` |
| 클래스 상속, 객체는 안드로이드가 만듦 | `X_Over` 트레이트를 채운 타입: `Service_Crust::made_by_android(…)` |

## 1. 콜백 인터페이스

### 메서드가 하나면 클로저

```c
button.setOnClickListener(&View_OnClickListener::new(move (&View _view) -> {
    count.set(count.get() + 1);
    label.setText(&format!("{count.get()}번 눌렀습니다"));
}));
```

값을 돌려주는 인터페이스도 같습니다. 클로저가 그 값을 돌려줍니다.

```c
button.setOnLongClickListener(&View_OnLongClickListener::new(move (&View _view) -> {
    label.setText("길게 눌렀습니다");
    return(true);
}));
```

수나 불리언이 오는 것도, 타입 매개변수가 있는 것도 자바의 선언 그대로 받습니다.

```c
check.setOnCheckedChangeListener(&CompoundButton_OnCheckedChangeListener::new(move (&CompoundButton _button, bool on) -> {
    label.setText(&format!("체크 상자: {on}"));
}));

Comparator<JavaString> by_length = Comparator::new((&JavaString a, &JavaString b) -> a.length() - b.length());
```

### 메서드가 여럿이면 트레이트를 채운 타입

인터페이스 `TextWatcher`에는 메서드가 셋 있습니다. 생성기가 `TextWatcher_Methods` 트레이트를 찍어 두었고, 필요한
메서드만 채웁니다.

```c
struct Typed {
    TextView shown;
}

impl TextWatcher_Methods for Typed {
    void afterTextChanged(&mut self, &Editable editable) {
        String text = editable.toString();

        self.shown.setText(&format!("글자 수 {text.chars().count()}: {text}"));
    }
}

edit.addTextChangedListener(&TextWatcher::implement(Typed { shown = typed.keep() }));
```

- 상태는 구조체의 필드입니다. 메서드는 `&mut self`를 받으므로 그대로 고칩니다.
- 채우지 않은 메서드는 아무것도 하지 않습니다.
- 인터페이스가 본문을 준 메서드(default 메서드)는, 채우지 않으면 자바가 쓴 대로 돕니다(안드로이드 13부터).
  `Comparator`를 클로저로 만든 뒤 `by_length.reversed()`를 부르면 자바의 `reversed`가 돌면서 우리 클로저를 부릅니다.

## 2. 클래스 상속

상속할 클래스와 고쳐 쓸 메서드는 빌드할 때 이름으로 정합니다.

```
node generate.mjs android.jar --extend build/gen \
    android/view/View:onDraw,onTouchEvent \
    android/app/Service:onStartCommand
```

그러면 클래스마다 세 가지가 나옵니다 (`android/view/View`의 경우).

| 나오는 것 | 무엇인가 |
|---|---|
| `View_Over` (CRust 트레이트) | 고쳐 쓸 메서드가 하나씩 들어 있습니다. 채운 것만 우리 것이 됩니다 |
| `View_Crust` (CRust 타입) | 그 객체입니다. `View`로 그대로 쓰입니다 |
| `dev.crust.gen.View_Crust` (자바 클래스) | `View`를 상속하고, 고쳐 쓴 메서드를 CRust 로 넘깁니다. 손댈 일이 없습니다 |

위 클래스가 열어 둔(abstract) 메서드는 이름을 적지 않아도 함께 들어갑니다. 그것을 답하지 않는 클래스는 자바가 객체를
만들어 주지 않기 때문입니다.

### 객체를 우리가 만드는 경우: 직접 그리는 뷰

```c
struct Board {
    Vec<(f32, f32)> dots;
    Paint paint;
}

impl View_Over for Board {
    void onDraw(&mut self, &View_Crust _this, &Canvas canvas) {
        canvas.drawColor(PAPER);

        for((f32 x, f32 y) in self.dots.iter().copied()) {
            canvas.drawCircle(x, y, 28.0, &self.paint);
        }
    }

    bool onTouchEvent(&mut self, &View_Crust this, &MotionEvent event) {
        if(event.getAction() == MotionEvent::ACTION_DOWN) {
            this.getParent().requestDisallowInterceptTouchEvent(true);
        }

        self.dots.push((event.getX(), event.getY()));
        this.invalidate();
        return(true);
    }
}

View_Crust board = View_Crust::new(Board { dots = Vec::new(), paint = paint.keep() }, &activity);

layout.addView(&board);
```

- `View_Crust::new`의 첫 인자가 우리 타입이고, 나머지는 자바 생성자의 인자입니다.
- `this`는 그 객체 자신입니다. 자바의 `this`처럼 위 클래스의 메서드를 부릅니다(`this.invalidate()`).
- 위 클래스가 가진 원래 메서드는 `this.above_onDraw(canvas)`로 부릅니다. 자바의 `super.onDraw(canvas)`입니다.

### 객체를 안드로이드가 만드는 경우: Service

서비스는 앱이 `startService`를 부르면 안드로이드가 객체를 만듭니다. 우리가 `new`를 부를 자리가 없으므로, 대신
"그 클래스의 객체가 생기면 이것으로 답하라"고 미리 등록합니다.

```c
struct Worker {
    u32 starts;
}

impl Service_Over for Worker {
    i32 onStartCommand(&mut self, &Service_Crust this, &Intent _intent, i32 _flags, i32 id) {
        self.starts += 1;
        Toast::makeText(this, &format!("CRust 서비스가 받았습니다 ({self.starts}번째)"), Toast::LENGTH_SHORT).show();
        return(Service::START_NOT_STICKY);
    }

    IBinder onBind(&mut self, &Service_Crust _this, &Intent _intent) {
        return(IBinder::null());
    }
}

// 라이브러리가 올라올 때 안드로이드가 한 번 부릅니다. 앱이 어떻게 시작됐든 불립니다.
#[unsafe(no_mangle)]
pub extern "C" void crust_android_load() {
    Service_Crust::made_by_android((&Service_Crust _service) -> {
        Box<dyn Service_Over> worker = Box::new(Worker { starts = 0 });

        return(worker);
    });
}
```

매니페스트에는 찍어 낸 자바 클래스의 이름을 적습니다.

```xml
<service android:name="dev.crust.gen.Service_Crust" android:exported="false" />
```

- 등록한 클로저는 서비스 객체가 생길 때마다 한 번 불려서 그 객체의 답(`Worker`)을 만듭니다. 그래서 객체마다
  상태가 따로 있고, 상태는 평범한 필드입니다.
- 클로저가 받는 `&Service_Crust`는 방금 생긴 그 객체입니다. 만들 때 필요한 것을 여기서 꺼내 구조체에 넣을 수 있습니다.
- 등록은 화면을 만드는 함수(`crust_android_main`)가 아니라 `crust_android_load`에서 합니다. 화면 없이 서비스만
  시작될 수도 있기 때문입니다. 이 함수는 써도 되고 안 써도 됩니다.
- `Application`과 `ContentProvider`도 똑같이 씁니다.

```c
impl ContentProvider_Over for Store {
    bool onCreate(&mut self, &ContentProvider_Crust _this) {
        return(true);
    }

    Cursor query_Uri_StringArray_String_StringArray_String(&mut self, &ContentProvider_Crust _this, &Uri uri, &[String] _columns, &str _where, &[String] _values, &str _order) {
        MatrixCursor rows = MatrixCursor::new(&["key", "value"]);
        …
        return(Cursor::borrowed(rows.raw()).keep());
    }
}
```

## 3. 뒤에서 일어나는 일

자바 쪽에는 고정된 클래스가 하나 있습니다(`dev.crust.Handler`, 어느 앱이든 같은 것).

**인터페이스.** `Handler`가 `java.lang.reflect.Proxy`로 그 인터페이스를 대신 섭니다. 인터페이스마다 자바 클래스를
만들지 않습니다. 호출이 오면 "몇 번 답, 메서드 이름, 인자들"을 CRust 로 넘기고, CRust 쪽에서 찍어 낸 코드가 이름으로
메서드를 골라 인자를 CRust 타입으로 바꿔 부릅니다.

**클래스.** 찍어 낸 자바 하위 클래스의 고쳐 쓴 메서드가 "몇 번 답, 몇 번째 메서드, 객체 자신, 인자들"을 넘깁니다.

```
안드로이드 ──▶ dev.crust.gen.Service_Crust.onStartCommand(intent, flags, id)      (자바, 찍어 낸 것)
                   │  처음이면: Handler.adopt(this) → CRust 가 등록된 클로저로 Worker 를 만들고 번호를 준다
                   ▼
               Handler.over(번호, 메서드 번호, this, 인자들)                        (자바 → CRust)
                   ▼
               Worker.onStartCommand(&mut self, &this, &intent, flags, id)          (CRust, 우리가 쓴 것)
```

**채우지 않은 메서드.** 트레이트의 기본 본문은 "이 호출은 그냥 둔다"고만 알립니다. 그러면 자바 쪽이 호출에서 돌아온
뒤에 위 클래스의 메서드(`super`)를 부릅니다.

## 4. 알아 둘 규칙

- **나중에 쓸 자바 객체는 `keep()`으로 쥡니다.** 콜백은 지금 호출이 끝난 뒤에 불리므로, 그때 쓸 객체는
  `label.keep()`으로 쥐어서 클로저나 구조체에 넣습니다. 안 쥔 것을 넣으려 하면 컴파일에서 걸립니다.
- **한 객체의 답은 한 번에 하나만 돕니다.** 고쳐 쓴 메서드 안에서 `above_…`로 위 클래스를 불렀는데 그것이 같은
  객체의 다른 고쳐 쓴 메서드로 돌아오면, 그 호출은 위 클래스가 답합니다. `&mut self`로 상태를 고치는 중에 같은
  객체로 다시 들어오지 못하게 한 것입니다.
- **다른 스레드에서 불리는 콜백**도 그대로 됩니다. 다만 다른 스레드로 넘길 자바 객체는 `jni::share(&label)`로
  만듭니다.
- **자바가 던진 예외**를 값으로 받으려면 `jni::attempt(() -> { … })`로 감쌉니다. 그 밖에서는 로그에 쓰고 넘어갑니다.
- **배열을 주고받는 콜백**도 됩니다. 받을 때는 `&[i32]`나 `&[Vec<i32>]`로 오고, 돌려줄 때는 `Vec<i32>`나
  `Vec<Vec<i32>>`를 돌려줍니다: `Greeter_Table::new((i32 size) -> Vec::init(Vec::init(size, size as usize), size as usize))`.
- **안드로이드의 추상 클래스**(카메라의 `CameraDevice.StateCallback` 같은 것)도 `--extend`로 같은 식으로 씁니다.
  열어 둔 메서드가 전부 트레이트에 들어옵니다.
- **아직 안 되는 것**: 자기 타입 매개변수를 가진 인터페이스 메서드에 답할 때 그 타입은 지워진 채로 옵니다.
