# The Tauri runtime loads SharePlugin by name and fills its argument classes
# by reflection, so R8 must not remove or rename them.
-keep class com.unrymf.wonders.SharePlugin { *; }
-keep class com.unrymf.wonders.ShareArgs { *; }
-keep class com.unrymf.wonders.SaveArgs { *; }
