package cc.spotirs.app

import android.Manifest
import android.app.UiModeManager
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.net.Uri
import android.os.Build
import android.os.Bundle
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import com.google.androidgamesdk.GameActivity

class MainActivity : GameActivity() {

    companion object {
        init {
            System.loadLibrary("spotirs")
        }

        @Volatile
        var instance: MainActivity? = null

        const val CMD_PLAY = 1
        const val CMD_PAUSE = 2
        const val CMD_TOGGLE = 3
        const val CMD_NEXT = 4
        const val CMD_PREVIOUS = 5
        const val CMD_STOP = 6
        const val CMD_SEEK = 7
    }

    external fun nativeSetSafeArea(top: Float, right: Float, bottom: Float, left: Float)
    external fun nativeSetTvMode(isTv: Boolean)
    external fun nativeMediaCommand(action: Int, arg: Long)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        instance = this

        // Edge-to-edge rendering for Liquid Glass across status bar, cutouts, and gesture nav bar
        WindowCompat.setDecorFitsSystemWindows(window, false)

        val uiMode = getSystemService(Context.UI_MODE_SERVICE) as? UiModeManager
        val isTv = uiMode?.currentModeType == Configuration.UI_MODE_TYPE_TELEVISION ||
            packageManager.hasSystemFeature(PackageManager.FEATURE_LEANBACK)
        nativeSetTvMode(isTv)

        ViewCompat.setOnApplyWindowInsetsListener(window.decorView) { _, insets ->
            val density = resources.displayMetrics.density.coerceAtLeast(1f)
            val bars = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
            )
            nativeSetSafeArea(
                bars.top / density,
                bars.right / density,
                bars.bottom / density,
                bars.left / density
            )
            insets
        }

        // Android 13+ notification permission for lock screen / media controls
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            if (ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS)
                != PackageManager.PERMISSION_GRANTED
            ) {
                ActivityCompat.requestPermissions(
                    this,
                    arrayOf(Manifest.permission.POST_NOTIFICATIONS),
                    1001
                )
            }
        }
    }

    override fun onDestroy() {
        if (instance === this) instance = null
        super.onDestroy()
    }

    @Suppress("unused")
    fun getFilesDirPath(): String = filesDir.absolutePath

    @Suppress("unused")
    fun copyToClipboard(text: String) {
        runOnUiThread {
            val cm = getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager ?: return@runOnUiThread
            cm.setPrimaryClip(ClipData.newPlainText("Spotirs", text))
        }
    }

    @Suppress("unused")
    fun readFromClipboard(): String? {
        val cm = getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager ?: return null
        val clip = cm.primaryClip ?: return null
        if (clip.itemCount == 0) return null
        return clip.getItemAt(0).coerceToText(this)?.toString()
    }

    @Suppress("unused")
    fun setLauncherIcon(index: Int) {
        val aliases = listOf(
            "cc.spotirs.app.MainActivityDefault",
            "cc.spotirs.app.MainActivitySpotify",
            "cc.spotirs.app.MainActivitySignal",
            "cc.spotirs.app.MainActivityGear",
            "cc.spotirs.app.MainActivityBoombox",
            "cc.spotirs.app.MainActivityEqualizer",
            "cc.spotirs.app.MainActivityHeadphones",
            "cc.spotirs.app.MainActivityStarburst",
            "cc.spotirs.app.MainActivityCassette",
            "cc.spotirs.app.MainActivityCrescent"
        )
        val target = index.coerceIn(0, aliases.lastIndex)
        val pm = packageManager
        val prefs = getSharedPreferences("spotirs_prefs", Context.MODE_PRIVATE)
        if (prefs.getInt("active_icon_alias", 0) == target) return
        prefs.edit().putInt("active_icon_alias", target).apply()

        runOnUiThread {
            try {
                // Enable target first so the launcher always sees at least one active entry point
                pm.setComponentEnabledSetting(
                    android.content.ComponentName(this, aliases[target]),
                    PackageManager.COMPONENT_ENABLED_STATE_ENABLED,
                    PackageManager.DONT_KILL_APP
                )
                for ((i, name) in aliases.withIndex()) {
                    if (i != target) {
                        pm.setComponentEnabledSetting(
                            android.content.ComponentName(this, name),
                            PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
                            PackageManager.DONT_KILL_APP
                        )
                    }
                }
            } catch (_: Exception) {
            }
        }
    }

    @Suppress("unused")
    fun openExternalUrl(url: String) {
        runOnUiThread {
            try {
                val intent = Intent(Intent.ACTION_VIEW, Uri.parse(url))
                intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                startActivity(intent)
            } catch (_: Exception) {
            }
        }
    }

    @Suppress("unused")
    fun updateMediaState(
        title: String,
        artist: String,
        album: String,
        artUrl: String,
        durationMs: Long,
        positionMs: Long,
        playing: Boolean,
        active: Boolean
    ) {
        val intent = Intent(this, MediaPlaybackService::class.java).apply {
            action = if (active) MediaPlaybackService.ACTION_UPDATE else MediaPlaybackService.ACTION_STOP
            putExtra(MediaPlaybackService.EXTRA_TITLE, title)
            putExtra(MediaPlaybackService.EXTRA_ARTIST, artist)
            putExtra(MediaPlaybackService.EXTRA_ALBUM, album)
            putExtra(MediaPlaybackService.EXTRA_ART_URL, artUrl)
            putExtra(MediaPlaybackService.EXTRA_DURATION, durationMs)
            putExtra(MediaPlaybackService.EXTRA_POSITION, positionMs)
            putExtra(MediaPlaybackService.EXTRA_PLAYING, playing)
        }
        try {
            if (active) {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    startForegroundService(intent)
                } else {
                    startService(intent)
                }
            } else {
                startService(intent)
            }
        } catch (_: Exception) {
        }
    }
}
