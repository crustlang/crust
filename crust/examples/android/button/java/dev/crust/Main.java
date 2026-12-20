package dev.crust;

import android.app.Activity;
import android.os.Bundle;

// The door Android comes in by: it loads the CRust library and hands the activity over to it.
// Nothing of the app is written here; these lines are the same for every app.
public class Main extends Activity {
    static {
        System.loadLibrary("button_crust");
    }

    native void created();

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        created();
    }
}
