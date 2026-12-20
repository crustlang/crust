package dev.crust;

import android.app.Activity;
import android.content.Intent;
import android.content.res.Configuration;
import android.os.Bundle;

// The door Android comes in by: it loads the app's CRust library and hands the activity over to it, and tells
// it what happens to the screen afterwards. Nothing of an app is written here; these lines are the same for
// every app. The name of the library comes from the manifest:
// <meta-data android:name="dev.crust.lib" android:value="…" /> on the activity.
public class Main extends Activity {
    native void created();

    native void told(String name, Object[] arguments);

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

    @Override protected void onStart() { super.onStart(); told("start", null); }
    @Override protected void onResume() { super.onResume(); told("resume", null); }
    @Override protected void onPause() { told("pause", null); super.onPause(); }
    @Override protected void onStop() { told("stop", null); super.onStop(); }
    @Override protected void onDestroy() { told("destroy", null); super.onDestroy(); }
    @Override public void onLowMemory() { super.onLowMemory(); told("low memory", null); }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        told("intent", new Object[] { intent });
    }

    @Override
    protected void onSaveInstanceState(Bundle state) {
        super.onSaveInstanceState(state);
        told("save", new Object[] { state });
    }

    @Override
    public void onConfigurationChanged(Configuration configuration) {
        super.onConfigurationChanged(configuration);
        told("configuration", new Object[] { configuration });
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        told("result", new Object[] { request, result, data });
    }

    @Override
    public void onRequestPermissionsResult(int request, String[] permissions, int[] results) {
        super.onRequestPermissionsResult(request, permissions, results);
        told("permissions", new Object[] { request, permissions, results });
    }
}
