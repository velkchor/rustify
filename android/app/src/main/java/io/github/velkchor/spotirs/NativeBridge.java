package io.github.velkchor.spotirs;

/**
 * JNI bridge to the native Rust engine (`libspotirs_android.so`).
 * Compiled for arm64-v8a, armeabi-v7a, x86_64, and x86 via cargo-ndk.
 */
public final class NativeBridge {
    private static final boolean LOADED;

    static {
        boolean ok;
        try {
            System.loadLibrary("spotirs_android");
            ok = true;
        } catch (Throwable ignored) {
            ok = false;
        }
        LOADED = ok;
    }

    private NativeBridge() {}

    public static boolean isLoaded() {
        return LOADED;
    }

    public static native String nativeInit(String dataDir);
    public static native String nativeAiPrompt(String prompt, String nowTitle, String nowArtist);
    public static native String nativeAutoEq(String deviceName);
    public static native String nativeVersion();
}
