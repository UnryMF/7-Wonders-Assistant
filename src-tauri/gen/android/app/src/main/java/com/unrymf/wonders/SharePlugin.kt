package com.unrymf.wonders

import android.app.Activity
import android.content.ContentValues
import android.content.Intent
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import androidx.core.content.FileProvider
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File

@InvokeArg
class ShareArgs {
  lateinit var path: String
  var mime: String = "text/csv"
}

@InvokeArg
class SaveArgs {
  lateinit var fileName: String
  lateinit var contents: String
  var mime: String = "text/csv"
}

/** Hands exported CSV files to Android: share sheet or public Downloads. */
@TauriPlugin
class SharePlugin(private val activity: Activity) : Plugin(activity) {

  @Command
  fun shareFile(invoke: Invoke) {
    try {
      val args = invoke.parseArgs(ShareArgs::class.java)
      val file = File(args.path)
      val uri = FileProvider.getUriForFile(activity, activity.packageName + ".fileprovider", file)
      val send = Intent(Intent.ACTION_SEND).apply {
        type = args.mime
        putExtra(Intent.EXTRA_STREAM, uri)
        putExtra(Intent.EXTRA_SUBJECT, file.name)
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
      }
      activity.startActivity(Intent.createChooser(send, file.name))
      invoke.resolve()
    } catch (e: Exception) {
      invoke.reject(e.message ?: "share failed")
    }
  }

  @Command
  fun saveToDownloads(invoke: Invoke) {
    try {
      val args = invoke.parseArgs(SaveArgs::class.java)
      val bytes = args.contents.toByteArray(Charsets.UTF_8)
      val location: String
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
        val values = ContentValues().apply {
          put(MediaStore.Downloads.DISPLAY_NAME, args.fileName)
          put(MediaStore.Downloads.MIME_TYPE, args.mime)
          put(MediaStore.Downloads.IS_PENDING, 1)
        }
        val resolver = activity.contentResolver
        val uri = resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values)
          ?: throw IllegalStateException("cannot create file in Downloads")
        resolver.openOutputStream(uri)?.use { it.write(bytes) }
          ?: throw IllegalStateException("cannot open file in Downloads")
        values.clear()
        values.put(MediaStore.Downloads.IS_PENDING, 0)
        resolver.update(uri, values, null, null)
        location = "Download/" + args.fileName
      } else {
        // Android 7–9: app-specific Downloads folder (no storage permission needed).
        val dir = activity.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS)
          ?: throw IllegalStateException("no external storage")
        val file = File(dir, args.fileName)
        file.writeBytes(bytes)
        location = file.absolutePath
      }
      val ret = JSObject()
      ret.put("location", location)
      invoke.resolve(ret)
    } catch (e: Exception) {
      invoke.reject(e.message ?: "save failed")
    }
  }
}
