package dev.crust;

import android.content.Context;
import android.content.pm.PackageManager;
import java.lang.reflect.InvocationHandler;
import java.lang.reflect.Method;
import java.lang.reflect.Proxy;

// Stands in for any Java interface that CRust code answers: each call on the object it makes is passed on to
// CRust with the number of the answer. A class that CRust code stands above passes its overridden methods on
// through over(). These lines are the same for every app.
public class Handler implements InvocationHandler {
    private static boolean loaded;
    private final long id;

    private Handler(long id) {
        this.id = id;
    }

    // Brings the app's CRust library in, once. Its name comes from the manifest:
    // <meta-data android:name="dev.crust.lib" android:value="…" /> inside <application>.
    public static synchronized void load(Context context) {
        if (loaded) return;
        try {
            System.loadLibrary(context.getPackageManager()
                .getApplicationInfo(context.getPackageName(), PackageManager.GET_META_DATA).metaData.getString("dev.crust.lib"));
        } catch (Exception problem) {
            throw new RuntimeException(problem);
        }
        loaded = true;
    }

    // An object that implements `face`; CRust calls this.
    public static Object make(Class<?> face, long id) {
        return Proxy.newProxyInstance(face.getClassLoader(), new Class<?>[] { face }, new Handler(id));
    }

    native Object invoke(long id, String name, Object[] arguments);

    // An overridden method of a class written out by generate.mjs --extend: the answer's number, the method's
    // number, the object itself and the arguments.
    public static native Object over(long id, int method, Object self, Object[] arguments);

    static native long adopted(String name, Object self);

    // An object that Android itself made (a service, a receiver named in the manifest) asks for the number of
    // its answers at its first call. 0 when CRust has none for its class.
    public static long adopt(Object self) {
        if (self instanceof Context) load((Context) self);
        return loaded ? adopted(self.getClass().getName(), self) : 0;
    }

    @Override
    public Object invoke(Object proxy, Method method, Object[] arguments) {
        // What every Java object is asked now and then is answered here, not in CRust.
        if (method.getDeclaringClass() == Object.class) {
            switch (method.getName()) {
                case "hashCode": return System.identityHashCode(proxy);
                case "equals": return proxy == arguments[0];
                default: return "crust handler " + id;
            }
        }
        Object back = invoke(id, method.getName(), arguments);
        return back != null ? back : zero(method.getReturnType());
    }

    // What a method gives back when CRust gave nothing: zero for a number, else null.
    public static Object zero(Class<?> type) {
        if (!type.isPrimitive() || type == void.class) return null;
        if (type == boolean.class) return false;
        if (type == char.class) return (char) 0;
        if (type == byte.class) return (byte) 0;
        if (type == short.class) return (short) 0;
        if (type == int.class) return 0;
        if (type == long.class) return 0L;
        if (type == float.class) return 0f;
        return 0d;
    }
}
