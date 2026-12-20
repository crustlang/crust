package dev.crust;

import android.app.Activity;
import android.os.Bundle;

// The door Android comes in by: it loads the app's CRust library and hands the activity over to it.
// Nothing of an app is written here; these lines are the same for every app. The name of the library comes
// from the manifest: <meta-data android:name="dev.crust.lib" android:value="…" /> on the activity.
public class Main extends Activity {
    native void created();

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        try {
            Bundle data = getPackageManager()
                .getActivityInfo(getComponentName(), android.content.pm.PackageManager.GET_META_DATA).metaData;
            System.loadLibrary(data.getString("dev.crust.lib"));
        } catch (Exception problem) {
            throw new RuntimeException(problem);
        }
        created();
    }
}
