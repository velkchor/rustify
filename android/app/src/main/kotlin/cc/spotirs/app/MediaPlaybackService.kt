package cc.spotirs.app

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import android.support.v4.media.MediaMetadataCompat
import android.support.v4.media.session.MediaSessionCompat
import android.support.v4.media.session.PlaybackStateCompat
import androidx.core.app.NotificationCompat
import androidx.media.app.NotificationCompat as MediaNotificationCompat
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.Executors

class MediaPlaybackService : Service() {

    companion object {
        const val CHANNEL_ID = "spotirs_playback"
        const val NOTIFICATION_ID = 4201

        const val ACTION_UPDATE = "cc.spotirs.app.MEDIA_UPDATE"
        const val ACTION_STOP = "cc.spotirs.app.MEDIA_STOP"
        const val ACTION_PLAY = "cc.spotirs.app.MEDIA_PLAY"
        const val ACTION_PAUSE = "cc.spotirs.app.MEDIA_PAUSE"
        const val ACTION_NEXT = "cc.spotirs.app.MEDIA_NEXT"
        const val ACTION_PREV = "cc.spotirs.app.MEDIA_PREV"

        const val EXTRA_TITLE = "title"
        const val EXTRA_ARTIST = "artist"
        const val EXTRA_ALBUM = "album"
        const val EXTRA_ART_URL = "art_url"
        const val EXTRA_DURATION = "duration"
        const val EXTRA_POSITION = "position"
        const val EXTRA_PLAYING = "playing"
    }

    private lateinit var mediaSession: MediaSessionCompat
    private lateinit var audioManager: AudioManager
    private var focusRequest: AudioFocusRequest? = null
    private var wakeLock: PowerManager.WakeLock? = null
    private val artExecutor = Executors.newSingleThreadExecutor()

    private var lastArtUrl: String = ""
    private var lastArtBitmap: Bitmap? = null
    private var curTitle: String = ""
    private var curArtist: String = ""
    private var curAlbum: String = ""
    private var curDuration: Long = 0
    private var curPosition: Long = 0
    private var curPlaying: Boolean = false

    private val noisyReceiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context?, intent: Intent?) {
            if (intent?.action == AudioManager.ACTION_AUDIO_BECOMING_NOISY && curPlaying) {
                MainActivity.instance?.nativeMediaCommand(MainActivity.CMD_PAUSE, 0L)
            }
        }
    }

    override fun onCreate() {
        super.onCreate()
        audioManager = getSystemService(Context.AUDIO_SERVICE) as AudioManager
        createChannel()

        val pm = getSystemService(Context.POWER_SERVICE) as PowerManager
        wakeLock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "Spotirs::PlaybackWakeLock")

        mediaSession = MediaSessionCompat(this, "SpotirsMediaSession").apply {
            setCallback(object : MediaSessionCompat.Callback() {
                override fun onPlay() {
                    requestAudioFocus()
                    MainActivity.instance?.nativeMediaCommand(MainActivity.CMD_PLAY, 0L)
                }

                override fun onPause() {
                    MainActivity.instance?.nativeMediaCommand(MainActivity.CMD_PAUSE, 0L)
                }

                override fun onSkipToNext() {
                    MainActivity.instance?.nativeMediaCommand(MainActivity.CMD_NEXT, 0L)
                }

                override fun onSkipToPrevious() {
                    MainActivity.instance?.nativeMediaCommand(MainActivity.CMD_PREVIOUS, 0L)
                }

                override fun onStop() {
                    MainActivity.instance?.nativeMediaCommand(MainActivity.CMD_STOP, 0L)
                    stopForegroundCompat()
                }

                override fun onSeekTo(pos: Long) {
                    MainActivity.instance?.nativeMediaCommand(MainActivity.CMD_SEEK, pos)
                }
            })
            isActive = true
        }

        registerReceiver(noisyReceiver, IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY))
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_PLAY -> MainActivity.instance?.nativeMediaCommand(MainActivity.CMD_PLAY, 0L)
            ACTION_PAUSE -> MainActivity.instance?.nativeMediaCommand(MainActivity.CMD_PAUSE, 0L)
            ACTION_NEXT -> MainActivity.instance?.nativeMediaCommand(MainActivity.CMD_NEXT, 0L)
            ACTION_PREV -> MainActivity.instance?.nativeMediaCommand(MainActivity.CMD_PREVIOUS, 0L)
            ACTION_STOP -> {
                releaseWakeLock()
                abandonAudioFocus()
                mediaSession.isActive = false
                stopForegroundCompat()
                stopSelf()
            }
            ACTION_UPDATE -> {
                curTitle = intent.getStringExtra(EXTRA_TITLE) ?: ""
                curArtist = intent.getStringExtra(EXTRA_ARTIST) ?: ""
                curAlbum = intent.getStringExtra(EXTRA_ALBUM) ?: ""
                val artUrl = intent.getStringExtra(EXTRA_ART_URL) ?: ""
                curDuration = intent.getLongExtra(EXTRA_DURATION, 0L)
                curPosition = intent.getLongExtra(EXTRA_POSITION, 0L)
                curPlaying = intent.getBooleanExtra(EXTRA_PLAYING, false)

                if (curPlaying) {
                    requestAudioFocus()
                    acquireWakeLock()
                } else {
                    releaseWakeLock()
                }

                if (artUrl.isNotEmpty() && artUrl != lastArtUrl) {
                    lastArtUrl = artUrl
                    lastArtBitmap = null
                    artExecutor.execute {
                        val bmp = fetchBitmap(artUrl)
                        if (bmp != null && lastArtUrl == artUrl) {
                            lastArtBitmap = bmp
                            pushMediaState()
                        }
                    }
                }
                pushMediaState()
            }
        }
        return START_NOT_STICKY
    }

    private fun pushMediaState() {
        val metaBuilder = MediaMetadataCompat.Builder()
            .putString(MediaMetadataCompat.METADATA_KEY_TITLE, curTitle)
            .putString(MediaMetadataCompat.METADATA_KEY_ARTIST, curArtist)
            .putString(MediaMetadataCompat.METADATA_KEY_ALBUM, curAlbum)
            .putLong(MediaMetadataCompat.METADATA_KEY_DURATION, curDuration)
        lastArtBitmap?.let {
            metaBuilder.putBitmap(MediaMetadataCompat.METADATA_KEY_ALBUM_ART, it)
            metaBuilder.putBitmap(MediaMetadataCompat.METADATA_KEY_ART, it)
        }
        mediaSession.setMetadata(metaBuilder.build())

        val actions = PlaybackStateCompat.ACTION_PLAY or
            PlaybackStateCompat.ACTION_PAUSE or
            PlaybackStateCompat.ACTION_PLAY_PAUSE or
            PlaybackStateCompat.ACTION_SKIP_TO_NEXT or
            PlaybackStateCompat.ACTION_SKIP_TO_PREVIOUS or
            PlaybackStateCompat.ACTION_SEEK_TO or
            PlaybackStateCompat.ACTION_STOP

        val state = if (curPlaying) PlaybackStateCompat.STATE_PLAYING else PlaybackStateCompat.STATE_PAUSED
        mediaSession.setPlaybackState(
            PlaybackStateCompat.Builder()
                .setActions(actions)
                .setState(state, curPosition, if (curPlaying) 1f else 0f)
                .build()
        )
        mediaSession.isActive = true

        val notification = buildNotification()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(
                NOTIFICATION_ID,
                notification,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK
            )
        } else {
            startForeground(NOTIFICATION_ID, notification)
        }
    }

    private fun buildNotification(): Notification {
        val launchIntent = Intent(this, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP
        }
        val contentPi = PendingIntent.getActivity(
            this, 0, launchIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )

        fun servicePi(action: String, code: Int): PendingIntent {
            val i = Intent(this, MediaPlaybackService::class.java).setAction(action)
            return PendingIntent.getService(
                this, code, i,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            )
        }

        val builder = NotificationCompat.Builder(this, CHANNEL_ID)
            .setSmallIcon(R.mipmap.ic_launcher)
            .setContentTitle(curTitle.ifEmpty { "Spotirs" })
            .setContentText(curArtist)
            .setSubText(curAlbum)
            .setLargeIcon(lastArtBitmap)
            .setContentIntent(contentPi)
            .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
            .setOnlyAlertOnce(true)
            .setOngoing(curPlaying)
            .addAction(
                android.R.drawable.ic_media_previous,
                "Previous",
                servicePi(ACTION_PREV, 1)
            )
            .addAction(
                if (curPlaying) android.R.drawable.ic_media_pause else android.R.drawable.ic_media_play,
                if (curPlaying) "Pause" else "Play",
                servicePi(if (curPlaying) ACTION_PAUSE else ACTION_PLAY, 2)
            )
            .addAction(
                android.R.drawable.ic_media_next,
                "Next",
                servicePi(ACTION_NEXT, 3)
            )
            .setStyle(
                MediaNotificationCompat.MediaStyle()
                    .setMediaSession(mediaSession.sessionToken)
                    .setShowActionsInCompactView(0, 1, 2)
            )
        return builder.build()
    }

    private fun createChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val mgr = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            val ch = NotificationChannel(
                CHANNEL_ID,
                "Spotirs Playback",
                NotificationManager.IMPORTANCE_LOW
            ).apply {
                description = "Media playback controls"
                setShowBadge(false)
            }
            mgr.createNotificationChannel(ch)
        }
    }

    private fun requestAudioFocus() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val req = focusRequest ?: AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
                .setAudioAttributes(
                    AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                        .build()
                )
                .setOnAudioFocusChangeListener { change ->
                    if (change == AudioManager.AUDIOFOCUS_LOSS || change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT) {
                        if (curPlaying) {
                            MainActivity.instance?.nativeMediaCommand(MainActivity.CMD_PAUSE, 0L)
                        }
                    }
                }
                .build()
                .also { focusRequest = it }
            audioManager.requestAudioFocus(req)
        }
    }

    private fun abandonAudioFocus() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            focusRequest?.let { audioManager.abandonAudioFocusRequest(it) }
        }
    }

    private fun acquireWakeLock() {
        wakeLock?.let {
            if (!it.isHeld) it.acquire(4 * 60 * 60 * 1000L)
        }
    }

    private fun releaseWakeLock() {
        wakeLock?.let {
            if (it.isHeld) it.release()
        }
    }

    private fun stopForegroundCompat() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
            stopForeground(STOP_FOREGROUND_REMOVE)
        } else {
            @Suppress("DEPRECATION")
            stopForeground(true)
        }
    }

    private fun fetchBitmap(url: String): Bitmap? {
        return try {
            val conn = URL(url).openConnection() as HttpURLConnection
            conn.connectTimeout = 5000
            conn.readTimeout = 5000
            conn.inputStream.use { BitmapFactory.decodeStream(it) }
        } catch (_: Exception) {
            null
        }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        try {
            unregisterReceiver(noisyReceiver)
        } catch (_: Exception) {
        }
        releaseWakeLock()
        abandonAudioFocus()
        mediaSession.release()
        artExecutor.shutdownNow()
        super.onDestroy()
    }
}
