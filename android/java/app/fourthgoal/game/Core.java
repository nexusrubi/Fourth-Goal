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
    /** The most pictures a second the screen can show. */
    static native void hertz(int n);
    static native int fps();
    static native void pause();
    static native boolean frame();
    /** The path of a clip that just finished, or null. */
    static native String clip();
    static native void given(boolean ok);
    /** A gamepad: its name, or "" when it is gone, then four stick values and sixteen buttons. */
    static native void pad(String name, float[] v);
    /** True once when the game wants a picture from the phone. */
    static native boolean album();
    static native void image(byte[] b);
    /** Text for the clipboard, or null. */
    static native String copied();
    /** True once when the game wants what is on the clipboard. */
    static native boolean paste();
    static native void pasted(String s);
}
