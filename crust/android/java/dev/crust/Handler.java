package dev.crust;

import java.lang.reflect.InvocationHandler;
import java.lang.reflect.Method;
import java.lang.reflect.Proxy;

// Stands in for any Java interface that CRust code answers: each call on the object it makes is passed on to
// CRust with the number of the closure. These lines are the same for every app.
public class Handler implements InvocationHandler {
    private final long id;

    private Handler(long id) {
        this.id = id;
    }

    // An object that implements `face`; CRust calls this.
    public static Object make(Class<?> face, long id) {
        return Proxy.newProxyInstance(face.getClassLoader(), new Class<?>[] { face }, new Handler(id));
    }

    native Object invoke(long id, Object[] arguments);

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
        return invoke(id, arguments);
    }
}
