package org.busya.timer;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.media.AudioAttributes;
import android.media.AudioFormat;
import android.media.AudioTrack;
import android.os.Build;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.PowerManager;
import android.os.SystemClock;
import android.os.VibrationEffect;
import android.os.Vibrator;

/**
 * Foreground service that keeps the countdown timer accurate while the app
 * is in the background and fires the alarm notification + sound at zero.
 */
public class TimerForegroundService extends Service {
    public static final String ACTION_START = "org.busya.timer.ACTION_START";
    public static final String ACTION_STOP = "org.busya.timer.ACTION_STOP";
    public static final String EXTRA_TARGET_ELAPSED_MS = "target_elapsed_ms";
    public static final String EXTRA_TITLE = "title";
    public static final String EXTRA_STOP_LABEL = "stop_label";

    private static final String CHANNEL_RUNNING = "busya_timer_running";
    private static final String CHANNEL_ALARM = "busya_timer_alarm";
    private static final int NOTIF_ID_RUNNING = 42;
    private static final int NOTIF_ID_ALARM = 43;

    private final Handler handler = new Handler(Looper.getMainLooper());
    private PowerManager.WakeLock wakeLock;
    private Runnable alarmRunnable;

    @Override
    public void onCreate() {
        super.onCreate();
        ensureChannels();
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        if (intent == null) {
            stopSelfClean();
            return START_NOT_STICKY;
        }
        String action = intent.getAction();
        if (ACTION_STOP.equals(action)) {
            stopSelfClean();
            return START_NOT_STICKY;
        }
        if (ACTION_START.equals(action)) {
            long targetElapsed = intent.getLongExtra(EXTRA_TARGET_ELAPSED_MS, 0L);
            String title = intent.getStringExtra(EXTRA_TITLE);
            if (title == null || title.isEmpty()) title = "BusyaTM Timer";
            String stopLabel = intent.getStringExtra(EXTRA_STOP_LABEL);
            if (stopLabel == null || stopLabel.isEmpty()) stopLabel = "Stop";

            long remaining = Math.max(0L, targetElapsed - SystemClock.elapsedRealtime());
            long targetWall = System.currentTimeMillis() + remaining;

            Notification notif = buildRunningNotification(title, stopLabel, targetWall);
            startForeground(NOTIF_ID_RUNNING, notif);
            acquireWakeLock(remaining + 10_000L);
            scheduleAlarm(remaining, title);
        }
        return START_NOT_STICKY;
    }

    private void scheduleAlarm(long delayMs, final String title) {
        cancelScheduledAlarm();
        alarmRunnable = new Runnable() {
            @Override
            public void run() {
                playSquareAlarm(TimerForegroundService.this);
                showAlarmNotification(title);
                stopSelfClean();
            }
        };
        handler.postDelayed(alarmRunnable, delayMs);
    }

    private void cancelScheduledAlarm() {
        if (alarmRunnable != null) {
            handler.removeCallbacks(alarmRunnable);
            alarmRunnable = null;
        }
    }

    private void acquireWakeLock(long timeoutMs) {
        releaseWakeLock();
        PowerManager pm = (PowerManager) getSystemService(Context.POWER_SERVICE);
        if (pm != null) {
            wakeLock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "BusyaTimer::Countdown");
            wakeLock.setReferenceCounted(false);
            wakeLock.acquire(Math.min(timeoutMs, 24L * 60L * 60L * 1000L));
        }
    }

    private void releaseWakeLock() {
        if (wakeLock != null && wakeLock.isHeld()) {
            try {
                wakeLock.release();
            } catch (Exception ignored) {
            }
        }
        wakeLock = null;
    }

    private void stopSelfClean() {
        cancelScheduledAlarm();
        releaseWakeLock();
        stopForeground(STOP_FOREGROUND_REMOVE);
        stopSelf();
    }

    @Override
    public void onDestroy() {
        cancelScheduledAlarm();
        releaseWakeLock();
        super.onDestroy();
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }

    private void ensureChannels() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            NotificationManager nm = (NotificationManager) getSystemService(Context.NOTIFICATION_SERVICE);
            if (nm == null) return;

            NotificationChannel running = new NotificationChannel(
                    CHANNEL_RUNNING,
                    getString(R.string.notif_channel_running),
                    NotificationManager.IMPORTANCE_LOW
            );
            running.setShowBadge(false);
            nm.createNotificationChannel(running);

            NotificationChannel alarm = new NotificationChannel(
                    CHANNEL_ALARM,
                    getString(R.string.notif_channel_alarm),
                    NotificationManager.IMPORTANCE_HIGH
            );
            alarm.enableVibration(true);
            nm.createNotificationChannel(alarm);
        }
    }

    private Notification buildRunningNotification(String title, String stopLabel, long targetWallMs) {
        Intent openIntent = new Intent(this, MainActivity.class);
        openIntent.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        int piFlags = PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE;
        PendingIntent contentPi = PendingIntent.getActivity(this, 0, openIntent, piFlags);

        Intent stopIntent = new Intent(this, TimerForegroundService.class);
        stopIntent.setAction(ACTION_STOP);
        PendingIntent stopPi = PendingIntent.getService(this, 1, stopIntent, piFlags);

        Notification.Builder b = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
                ? new Notification.Builder(this, CHANNEL_RUNNING)
                : new Notification.Builder(this);

        b.setSmallIcon(android.R.drawable.ic_lock_idle_alarm)
                .setContentTitle(title)
                .setContentIntent(contentPi)
                .setOngoing(true)
                .setOnlyAlertOnce(true)
                .setWhen(targetWallMs)
                .setShowWhen(true)
                .setUsesChronometer(true);

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
            b.setChronometerCountDown(true);
        }

        b.addAction(new Notification.Action.Builder(
                android.R.drawable.ic_media_pause,
                stopLabel,
                stopPi
        ).build());

        return b.build();
    }

    private void showAlarmNotification(String title) {
        NotificationManager nm = (NotificationManager) getSystemService(Context.NOTIFICATION_SERVICE);
        if (nm == null) return;

        Intent openIntent = new Intent(this, MainActivity.class);
        openIntent.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        PendingIntent contentPi = PendingIntent.getActivity(
                this,
                2,
                openIntent,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
        );

        Notification.Builder b = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
                ? new Notification.Builder(this, CHANNEL_ALARM)
                : new Notification.Builder(this);

        b.setSmallIcon(android.R.drawable.ic_lock_idle_alarm)
                .setContentTitle(title)
                .setContentText("00:00")
                .setContentIntent(contentPi)
                .setAutoCancel(true);

        nm.notify(NOTIF_ID_ALARM, b.build());
    }

    /**
     * Plays the 5-beep 800 Hz square-wave alarm matching the original HTML Web Audio output,
     * plus a short vibration pattern.
     */
    public static void playSquareAlarm(final Context ctx) {
        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    Vibrator v = (Vibrator) ctx.getSystemService(Context.VIBRATOR_SERVICE);
                    if (v != null && v.hasVibrator()) {
                        long[] pattern = {0, 250, 150, 250, 150, 250};
                        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                            v.vibrate(VibrationEffect.createWaveform(pattern, -1));
                        } else {
                            v.vibrate(pattern, -1);
                        }
                    }

                    final int sampleRate = 22050;
                    final int totalSamples = (int) (sampleRate * 2.0);
                    short[] pcm = new short[totalSamples];
                    final double freq = 800.0;
                    for (int i = 0; i < totalSamples; i++) {
                        double t = i / (double) sampleRate;
                        int beepIdx = (int) (t / 0.4);
                        double local = t - beepIdx * 0.4;
                        if (beepIdx >= 5 || local >= 0.3) {
                            pcm[i] = 0;
                            continue;
                        }
                        double env;
                        if (local < 0.05) env = local / 0.05;
                        else if (local <= 0.25) env = 1.0;
                        else env = (0.3 - local) / 0.05;
                        double wave = Math.sin(2.0 * Math.PI * freq * t) >= 0.0 ? 1.0 : -1.0;
                        pcm[i] = (short) (wave * env * 12000.0);
                    }

                    int minBuf = AudioTrack.getMinBufferSize(
                            sampleRate,
                            AudioFormat.CHANNEL_OUT_MONO,
                            AudioFormat.ENCODING_PCM_16BIT
                    );
                    AudioTrack track = new AudioTrack.Builder()
                            .setAudioAttributes(new AudioAttributes.Builder()
                                    .setUsage(AudioAttributes.USAGE_ALARM)
                                    .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                                    .build())
                            .setAudioFormat(new AudioFormat.Builder()
                                    .setSampleRate(sampleRate)
                                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                                    .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
                                    .build())
                            .setBufferSizeInBytes(Math.max(minBuf, pcm.length * 2))
                            .setTransferMode(AudioTrack.MODE_STATIC)
                            .build();

                    track.write(pcm, 0, pcm.length);
                    track.play();
                    Thread.sleep(2100);
                    track.stop();
                    track.release();
                } catch (Exception ignored) {
                }
            }
        }, "BusyaAlarm").start();
    }
}
