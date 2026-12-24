package app.fourthgoal.game;

/** The Rust side (src/mobile.rs). Everything but init runs on the drawing thread. */
final class Core {
    static { System.loadLibrary("fourthgoal"); }
    static native void init(Object context, String home);
    static native void start();
    static native void resize(float w, float h, float scale, float left, float top, float right, float bottom);
    static native void touch(int phase, int id, float x, float y);
    static native void text(String s);
    static native boolean key(int k);
    static native int fps();
    static native void pause();
    static native boolean frame();
    /** The path of a clip that just finished, or null. */
    static native String clip();
    static native void given(boolean ok);
}
