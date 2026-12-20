package dev.crust;

import android.view.View;

// A click listener that passes every click on to CRust, with the number it was made with.
// Android wants a Java object here; these lines are the same for every app.
public class Click implements View.OnClickListener {
    private final long id;

    public Click(long id) {
        this.id = id;
    }

    native void clicked(long id, View view);

    @Override
    public void onClick(View view) {
        clicked(id, view);
    }
}
