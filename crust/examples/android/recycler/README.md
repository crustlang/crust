# Recycler CRust on Android

안드로이드 자체에 들어 있지 않은 라이브러리(androidx)를 CRust에서 쓰는 앱입니다. 카드 1,000장의 목록을
`RecyclerView`와 `CardView`로 만들고, 줄을 채우는 어댑터를 `src/recycler.crs`가 맡습니다.

An app that uses Android libraries from outside Android itself (androidx): a list of a thousand cards made with
`RecyclerView` and `CardView`, with the adapter that fills the rows written in `src/recycler.crs`.

## 빌드가 하는 일 · What the build does

| 단계 · step | 내용 · what |
|---|---|
| 받아 오기 | `crust/android/fetch.mjs`가 구글 저장소에서 두 라이브러리와 그것들이 필요로 하는 것을 받습니다: 모두 28개, 3.9 MB · the two libraries come down with what they need: 28 in all |
| 리소스 | `.aar`마다 든 `res/`를 `aapt2`로 컴파일해 APK에 합치고, 라이브러리가 자기 리소스를 찾는 `R` 클래스를 만듭니다 · each library's resources go into the .apk, with the class `R` it finds them through |
| 클래스 묶기 | `generate.mjs --bind`가 두 라이브러리의 클래스 92개를 CRust로 찍습니다 (`mod bound;`) · the 92 classes of the two libraries are written out for CRust |
| 상속 | `generate.mjs --extend`가 `RecyclerView.Adapter`와 `RecyclerView.ViewHolder` 아래에 서는 자바 클래스를 찍습니다 · Java classes that stand below the adapter and the holder |
| dex | 문 클래스, 찍어 낸 클래스, `R`, 그리고 라이브러리 28개가 `classes.dex`가 됩니다 · the door, the classes written out, `R` and the 28 libraries |

```
bash build.sh            # build/recycler-crust.apk (x86_64 + arm64, 2.0 MB)
bash build.sh install    # adb 가 보는 기기나 에뮬레이터에 설치하고 실행 · install and start
```

첫 빌드에는 네트워크가 필요합니다. 받은 파일은 `build/libs`에 남습니다 · the first build needs the network; what
came down stays in `build/libs`.

## 하지 않는 것 · What is not done

- 안 쓰는 코드를 덜어내지 않습니다. 라이브러리 28개가 통째로 들어가서 APK가 2.0 MB입니다 · nothing takes the
  unused code out: the 28 libraries go in whole
- 매니페스트를 합치지 않습니다. 라이브러리가 제 매니페스트에 적은 권한이나 서비스는 앱의 매니페스트에 손으로
  옮깁니다(이 두 라이브러리에는 없습니다) · manifests are not merged: what a library names in its own goes into the
  app's by hand

## 확인한 것 · Checked

2026-12-20, 실제 폰(POCO F3, arm64, Android 13): 목록이 뜨고, 1,000줄을 스크롤하는 동안 카드는 16장만 만들어져
176번 넘게 다시 채워졌습니다. 카드를 누르면 그 줄 번호가 토스트로 나옵니다(190번째, 192번째 줄에서 확인).

On a real phone: the list shows; while its thousand rows were scrolled, 16 cards were made and filled again more
than 176 times; a click on a card tells its row.
