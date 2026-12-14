package com.wintv.remote;

import android.content.pm.ActivityInfo;
import android.graphics.Color;
import android.os.Bundle;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;
import android.webkit.JavascriptInterface;
import androidx.activity.OnBackPressedCallback;
import androidx.core.graphics.Insets;
import androidx.core.view.ViewCompat;
import androidx.core.view.WindowCompat;
import androidx.core.view.WindowInsetsCompat;
import androidx.core.view.WindowInsetsControllerCompat;
import com.getcapacitor.BridgeActivity;

/**
 * Actividad principal de Capacitor para **WinTV Remote**.
 *
 * <p>Configura el estilo edge-to-edge oscuro respetando barra de estado y muesca (cutout)
 * mediante WindowInsetsCompat, expone el puente JavaScript {@code window.WinTVNative}
 * (orientación dinámica y pantalla siempre encendida durante sesiones de mando) y delega
 * el botón físico/gesto Atrás de Android hacia la interfaz React antes de cerrar la app.
 */
public class MainActivity extends BridgeActivity {
    private OnBackPressedCallback backCallback;

    /**
     * Inicializa la ventana edge-to-edge, registra los puentes nativos y configura el botón Atrás.
     */
    @Override
    public void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        Window window = getWindow();
        WindowCompat.setDecorFitsSystemWindows(window, false);
        window.setStatusBarColor(Color.parseColor("#070b14"));
        window.setNavigationBarColor(Color.parseColor("#0f172a"));

        WindowInsetsControllerCompat controller =
            WindowCompat.getInsetsController(window, window.getDecorView());
        if (controller != null) {
            controller.setAppearanceLightStatusBars(false);
            controller.setAppearanceLightNavigationBars(false);
        }

        // Aplicamos padding dinámico por systemBars + displayCutout para que la barra superior nunca se solape.
        View content = findViewById(android.R.id.content);
        if (content != null) {
            content.setBackgroundColor(Color.parseColor("#070b14"));
            ViewCompat.setOnApplyWindowInsetsListener(content, (v, windowInsets) -> {
                Insets bars = windowInsets.getInsets(
                    WindowInsetsCompat.Type.systemBars() | WindowInsetsCompat.Type.displayCutout()
                );
                v.setPadding(bars.left, bars.top, bars.right, bars.bottom);
                return WindowInsetsCompat.CONSUMED;
            });
        }

        if (this.bridge != null && this.bridge.getWebView() != null) {
            this.bridge.getWebView().addJavascriptInterface(new WinTVNativeBridge(), "WinTVNative");
        }

        // Permite que React cierre modales o vuelva a la pestaña Control antes de salir de la app.
        backCallback = new OnBackPressedCallback(true) {
            @Override
            public void handleOnBackPressed() {
                if (bridge != null && bridge.getWebView() != null) {
                    bridge.getWebView().evaluateJavascript(
                        "window.WinTVOnBack ? window.WinTVOnBack() : 'exit'",
                        value -> {
                            if ("\"exit\"".equals(value)) {
                                setEnabled(false);
                                getOnBackPressedDispatcher().onBackPressed();
                                setEnabled(true);
                            }
                        }
                    );
                } else {
                    setEnabled(false);
                    getOnBackPressedDispatcher().onBackPressed();
                    setEnabled(true);
                }
            }
        };
        getOnBackPressedDispatcher().addCallback(this, backCallback);
    }

    /**
     * Puente nativo invocado desde JavaScript vía {@code window.WinTVNative}.
     */
    public class WinTVNativeBridge {
        /**
         * Bloquea la orientación de pantalla en horizontal o vertical al usar Gamepad Pro.
         *
         * @param mode {@code "landscape"}, {@code "portrait"} o cualquier otro valor para automático.
         */
        @JavascriptInterface
        public void setOrientation(String mode) {
            runOnUiThread(() -> {
                if ("landscape".equalsIgnoreCase(mode)) {
                    setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE);
                } else if ("portrait".equalsIgnoreCase(mode)) {
                    setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_PORTRAIT);
                } else {
                    setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED);
                }
            });
        }

        /**
         * Mantiene la pantalla encendida mientras el usuario juega desde la pestaña Mando Pro.
         *
         * @param enabled {@code true} para activar {@code FLAG_KEEP_SCREEN_ON}; {@code false} para liberar.
         */
        @JavascriptInterface
        public void setKeepScreenOn(boolean enabled) {
            runOnUiThread(() -> {
                if (enabled) {
                    getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
                } else {
                    getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
                }
            });
        }
    }
}
