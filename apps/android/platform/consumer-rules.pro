# R8 keep rules for libwebrtc (io.github.webrtc-sdk:android; the AAR ships none). The native library
# (libjingle_peerconnection_so) registers JNI methods and calls back into the org.webrtc classes by
# name, so the whole package and every native method must survive shrinking and renaming.
-keep class org.webrtc.** { *; }
-keepclasseswithmembernames class org.webrtc.** { native <methods>; }
-dontwarn org.webrtc.**
# The same AAR bundles org.jni_zero (JniInit and friends): libjingle's JNI_OnLoad looks these classes up by
# name, and without this rule the release app aborts in System.loadLibrary ("java_class == null in call to
# GetStaticMethodID"), found by the release gate (GATE_ONLY=release).
-keep class org.jni_zero.** { *; }
-keepclasseswithmembernames class org.jni_zero.** { native <methods>; }
-dontwarn org.jni_zero.**
