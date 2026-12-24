package app.fourthgoal.game;

import android.app.Activity;
import android.content.Context;
import android.graphics.Insets;
import android.opengl.GLSurfaceView;
import android.os.*;
import android.text.InputType;
import android.view.*;
import android.view.inputmethod.*;
import javax.microedition.khronos.egl.EGLConfig;
import javax.microedition.khronos.opengles.GL10;

public final class MainActivity extends Activity {
    private Screen screen;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        Core.init(getApplicationContext(), getFilesDir().getPath());
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        setVolumeControlStream(android.media.AudioManager.STREAM_MUSIC);
        screen = new Screen();
        setContentView(screen);
        screen.requestFocus();
        whole();
    }
    /** The whole screen, without the system's bars. They come back for a moment with a swipe. */
    @SuppressWarnings("deprecation") private void whole() {
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            WindowInsetsController c = getWindow().getDecorView().getWindowInsetsController();
            if (c != null) { c.hide(WindowInsets.Type.systemBars()); c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE); }
        } else getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_STABLE);
    }
    @Override public void onWindowFocusChanged(boolean f) { super.onWindowFocusChanged(f); if (f) whole(); }
    @Override protected void onPause() { screen.queueEvent(Core::pause); screen.onPause(); super.onPause(); }
    @Override protected void onResume() { super.onResume(); screen.onResume(); }
    @Override public void onBackPressed() { screen.queueEvent(() -> { if (!Core.key(2)) runOnUiThread(() -> moveTaskToBack(true)); }); }

    /** Copies a clip into the phone's gallery. Older phones keep it in the game's own folder. */
    private boolean keep(String path) {
        if (Build.VERSION.SDK_INT < 29) return false;
        android.content.ContentResolver c = getContentResolver(); android.net.Uri at = null;
        try {
            java.io.File f = new java.io.File(path); android.content.ContentValues v = new android.content.ContentValues();
            v.put(android.provider.MediaStore.MediaColumns.DISPLAY_NAME, f.getName()); v.put(android.provider.MediaStore.MediaColumns.MIME_TYPE, "video/mp4");
            v.put(android.provider.MediaStore.MediaColumns.RELATIVE_PATH, "Movies/Fourth and Goal"); v.put(android.provider.MediaStore.MediaColumns.IS_PENDING, 1);
            at = c.insert(android.provider.MediaStore.Video.Media.EXTERNAL_CONTENT_URI, v); if (at == null) return false;
            try (java.io.InputStream in = new java.io.FileInputStream(f); java.io.OutputStream out = c.openOutputStream(at)) { byte[] b = new byte[65536]; for (int n; (n = in.read(b)) > 0; ) out.write(b, 0, n); }
            v.clear(); v.put(android.provider.MediaStore.MediaColumns.IS_PENDING, 0); c.update(at, v, null, null); f.delete(); return true;
        } catch (Exception e) { if (at != null) c.delete(at, null, null); return false; }
    }

    private final class Screen extends GLSurfaceView implements GLSurfaceView.Renderer {
        private final Handler main = new Handler(Looper.getMainLooper());
        private float w = 1, h = 1, l, t, r, b;
        private boolean typing;
        private int fps;

        Screen() {
            super(MainActivity.this);
            setEGLContextClientVersion(3);
            setEGLConfigChooser(8, 8, 8, 0, 0, 0);
            setPreserveEGLContextOnPause(true);
            setFocusable(true);
            setFocusableInTouchMode(true);
            setRenderer(this);
        }
        private void size() { final float a = w, c = h, s = getResources().getDisplayMetrics().density, l = this.l, t = this.t, r = this.r, b = this.b; queueEvent(() -> Core.resize(a, c, s, l, t, r, b)); }
        @Override public WindowInsets onApplyWindowInsets(WindowInsets i) {
            if (Build.VERSION.SDK_INT >= 30) { Insets a = i.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout() | WindowInsets.Type.ime()); l = a.left; t = a.top; r = a.right; b = a.bottom; size(); }
            else if (Build.VERSION.SDK_INT >= 28 && i.getDisplayCutout() != null) { DisplayCutout c = i.getDisplayCutout(); l = c.getSafeInsetLeft(); t = c.getSafeInsetTop(); r = c.getSafeInsetRight(); b = c.getSafeInsetBottom(); size(); }
            return i;
        }
        @Override public void onSurfaceCreated(GL10 gl, EGLConfig c) { Core.start(); }
        @Override public void onSurfaceChanged(GL10 gl, int a, int c) { post(() -> { w = a; h = c; size(); }); Core.resize(a, c, getResources().getDisplayMetrics().density, l, t, r, b); }
        @Override public void onDrawFrame(GL10 gl) { boolean want = Core.frame(); final String clip = Core.clip(); if (clip != null) new Thread(() -> { final boolean ok = keep(clip); queueEvent(() -> Core.given(ok)); }).start(); int n = Core.fps(); if (n != fps) { fps = n; if (Build.VERSION.SDK_INT >= 30) getHolder().getSurface().setFrameRate(n, android.view.Surface.FRAME_RATE_COMPATIBILITY_DEFAULT); } if (want != typing) { typing = want; main.post(() -> keyboard(want)); } }
        private void keyboard(boolean on) {
            InputMethodManager m = (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
            if (on) { requestFocus(); m.restartInput(this); m.showSoftInput(this, 0); } else { m.hideSoftInputFromWindow(getWindowToken(), 0); whole(); }
        }
        @Override public boolean onTouchEvent(MotionEvent e) {
            int a = e.getActionMasked(), i = e.getActionIndex();
            if (a == MotionEvent.ACTION_MOVE) { for (int k = 0; k < e.getPointerCount(); k++) touch(1, e.getPointerId(k), e.getX(k), e.getY(k)); }
            else if (a == MotionEvent.ACTION_DOWN || a == MotionEvent.ACTION_POINTER_DOWN) touch(0, e.getPointerId(i), e.getX(i), e.getY(i));
            else if (a == MotionEvent.ACTION_UP || a == MotionEvent.ACTION_POINTER_UP) {
                touch(2, e.getPointerId(i), e.getX(i), e.getY(i));
                // The keyboard may have been put away while a field was still being edited.
                if (typing) main.postDelayed(() -> { if (typing) keyboard(true); }, 80);
            }
            else if (a == MotionEvent.ACTION_CANCEL) for (int k = 0; k < e.getPointerCount(); k++) touch(3, e.getPointerId(k), e.getX(k), e.getY(k));
            return true;
        }
        private void touch(int phase, int id, float x, float y) { queueEvent(() -> Core.touch(phase, id, x, y)); }

        @Override public boolean onCheckIsTextEditor() { return typing; }
        @Override public InputConnection onCreateInputConnection(EditorInfo o) {
            o.inputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS | InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD;
            o.imeOptions = EditorInfo.IME_ACTION_DONE | EditorInfo.IME_FLAG_NO_EXTRACT_UI | EditorInfo.IME_FLAG_NO_FULLSCREEN;
            return new BaseInputConnection(this, false) {
                private String part = "";
                private void put(String s) { final int n = part.codePointCount(0, part.length()); queueEvent(() -> { for (int i = 0; i < n; i++) Core.key(0); if (!s.isEmpty()) Core.text(s); }); }
                @Override public boolean commitText(CharSequence s, int c) { put(s.toString()); part = ""; return true; }
                @Override public boolean setComposingText(CharSequence s, int c) { put(s.toString()); part = s.toString(); return true; }
                @Override public boolean finishComposingText() { part = ""; return true; }
                @Override public boolean deleteSurroundingText(int before, int after) { queueEvent(() -> { for (int i = 0; i < before; i++) Core.key(0); }); return true; }
                @Override public boolean performEditorAction(int a) { queueEvent(() -> Core.key(1)); return true; }
            };
        }
        @Override public boolean onKeyDown(int k, KeyEvent e) {
            if (k == KeyEvent.KEYCODE_DEL) { queueEvent(() -> Core.key(0)); return true; }
            if (k == KeyEvent.KEYCODE_ENTER) { queueEvent(() -> Core.key(1)); return true; }
            int c = e.getUnicodeChar();
            if (c > 31) { queueEvent(() -> Core.text(new String(Character.toChars(c)))); return true; }
            return super.onKeyDown(k, e);
        }
    }
}
