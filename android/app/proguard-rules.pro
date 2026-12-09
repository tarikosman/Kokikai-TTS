-keepattributes *Annotation*, InnerClasses
-keep class de.kokikaitts.android.KokikaiNative { *; }
-keep interface de.kokikaitts.android.PcmStreamCallback { *; }
-keep interface de.kokikaitts.android.DownloadProgressCallback { *; }
-keep class de.kokikaitts.android.ui.** { *; }
-keepclassmembers class de.kokikaitts.android.ui.** {
    *** Companion;
}
