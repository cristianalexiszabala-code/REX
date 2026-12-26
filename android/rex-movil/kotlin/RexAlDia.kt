// Partidas al día con REX cerrado: Android despierta esta tarea al llegar a un wifi y cada 15 minutos
// mientras siga conectado; Rust (src/fondo.rs, al_dia.rs) habla con el PC. Va en su propio proceso.
// Firmado: CAZU
package com.cazu.rex.movil

import android.app.ActivityManager
import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.Context
import android.os.Process
import android.util.Log

object AlDiaNativo {
    init { System.loadLibrary("rex_movil_lib") }
    @JvmStatic external fun ronda(datos: String): Boolean
    @JvmStatic external fun parar()
}

class RexAlDia : JobService() {
    override fun onStartJob(p: JobParameters): Boolean {
        // Con REX a la vista lo hace la propia página, y con un juego de consola abierto no se toca nada.
        if (enUso()) return false
        Thread {
            val listo = try { AlDiaNativo.ronda(filesDir.parentFile!!.absolutePath) } catch (e: Throwable) { Log.e("RexAlDia", "ronda", e); true }
            jobFinished(p, !listo)
        }.start()
        return true
    }

    override fun onStopJob(p: JobParameters): Boolean {
        try { AlDiaNativo.parar() } catch (_: Throwable) {}
        return true
    }

    private fun enUso(): Boolean {
        val m = getSystemService(ACTIVITY_SERVICE) as ActivityManager
        return m.runningAppProcesses.orEmpty().any {
            it.uid == Process.myUid() && it.pid != Process.myPid() &&
                (it.processName.endsWith(":ps1") || it.importance <= ActivityManager.RunningAppProcessInfo.IMPORTANCE_VISIBLE)
        }
    }

    companion object {
        private const val ID = 4601

        /** La llama Rust (fondo.rs). Si ya está puesta no la reinicia: empezaría a contar otra vez. */
        @JvmStatic
        fun programar(ctx: Context, si: Boolean) {
            val s = ctx.getSystemService(Context.JOB_SCHEDULER_SERVICE) as JobScheduler
            if (!si) return s.cancel(ID)
            if (s.allPendingJobs.any { it.id == ID }) return
            s.schedule(JobInfo.Builder(ID, ComponentName(ctx, RexAlDia::class.java))
                .setRequiredNetworkType(JobInfo.NETWORK_TYPE_UNMETERED)
                .setPeriodic(15 * 60_000L)
                .setPersisted(true) // sigue tras reiniciar el celular
                .build())
        }
    }
}
