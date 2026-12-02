package com.silentinput.app.ui

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.unit.dp
import com.silentinput.app.model.TrackpadVectorMath
import kotlin.math.abs
import kotlin.math.hypot

internal fun DrawScope.drawTrackpadBackdrop(
    minimalStyle: Boolean,
    totalPlaneRotationDeg: Float,
    dotColor: Color,
    tiltIndicatorColor: Color,
    showPalmGuard: Boolean,
    palmGuardMm: Float,
    xdpi: Float,
    ydpi: Float,
    fallbackDensity: Float,
    palmGuardFillColor: Color,
    palmGuardLineColor: Color,
    activeTouchPoints: List<Offset> = emptyList(),
    touchGlowAlpha: Float = 0f,
    touchGlowColor: Color = Color.Unspecified
) {
    if (minimalStyle && size.width > 0f && size.height > 0f) {
        val step = 16.dp.toPx()
        val radius = 1.dp.toPx()
        val center = Offset(size.width * 0.5f, size.height * 0.5f)
        val visualRot = -totalPlaneRotationDeg
        clipRect {
            rotate(degrees = visualRot, pivot = center) {
                val halfDiag = hypot(size.width, size.height) * 0.5f + step
                val nSteps = (halfDiag / step).toInt()
                for (iy in -nSteps..nSteps) {
                    val y = center.y + iy * step
                    for (ix in -nSteps..nSteps) {
                        val x = center.x + ix * step
                        drawCircle(
                            color = dotColor,
                            radius = radius,
                            center = Offset(x, y)
                        )
                    }
                }
                if (abs(totalPlaneRotationDeg) >= 1f) {
                    val tipY = center.y - minOf(size.width, size.height) * 0.34f
                    val arm = 8.dp.toPx()
                    val strokeW = 2.dp.toPx()
                    drawLine(
                        color = tiltIndicatorColor,
                        start = Offset(center.x - arm, tipY + arm * 0.85f),
                        end = Offset(center.x, tipY),
                        strokeWidth = strokeW,
                        cap = StrokeCap.Round
                    )
                    drawLine(
                        color = tiltIndicatorColor,
                        start = Offset(center.x, tipY),
                        end = Offset(center.x + arm, tipY + arm * 0.85f),
                        strokeWidth = strokeW,
                        cap = StrokeCap.Round
                    )
                }
            }
        }
    }
    if (showPalmGuard && size.width > 0f && size.height > 0f) {
        val (guardX, guardBottomY) = TrackpadVectorMath.edgePalmGuardPx(
            widthPx = size.width.toInt(),
            heightPx = size.height.toInt(),
            xdpi = xdpi,
            ydpi = ydpi,
            fallbackDensity = fallbackDensity,
            edgePalmMm = palmGuardMm
        )
        if (guardX > 0f) {
            drawRect(
                color = palmGuardFillColor,
                topLeft = Offset.Zero,
                size = Size(guardX, size.height)
            )
            drawLine(
                color = palmGuardLineColor,
                start = Offset(guardX, 0f),
                end = Offset(guardX, size.height - guardBottomY),
                strokeWidth = 1.dp.toPx()
            )
            drawRect(
                color = palmGuardFillColor,
                topLeft = Offset(size.width - guardX, 0f),
                size = Size(guardX, size.height)
            )
            drawLine(
                color = palmGuardLineColor,
                start = Offset(size.width - guardX, 0f),
                end = Offset(size.width - guardX, size.height - guardBottomY),
                strokeWidth = 1.dp.toPx()
            )
        }
        if (guardBottomY > 0f) {
            val innerWidth = (size.width - 2f * guardX).coerceAtLeast(0f)
            if (innerWidth > 0f) {
                drawRect(
                    color = palmGuardFillColor,
                    topLeft = Offset(guardX, size.height - guardBottomY),
                    size = Size(innerWidth, guardBottomY)
                )
                drawLine(
                    color = palmGuardLineColor,
                    start = Offset(guardX, size.height - guardBottomY),
                    end = Offset(size.width - guardX, size.height - guardBottomY),
                    strokeWidth = 1.dp.toPx()
                )
            }
        }
    }
    if (touchGlowAlpha > 0.01f && activeTouchPoints.isNotEmpty() && touchGlowColor != Color.Unspecified) {
        val haloRadius = 42.dp.toPx()
        val ringRadius = 11.dp.toPx()
        val ringStroke = 1.25.dp.toPx()
        if (activeTouchPoints.size >= 2) {
            val lineColor = touchGlowColor.copy(alpha = 0.16f * touchGlowAlpha)
            for (i in 0 until activeTouchPoints.lastIndex) {
                drawLine(
                    color = lineColor,
                    start = activeTouchPoints[i],
                    end = activeTouchPoints[i + 1],
                    strokeWidth = 1.dp.toPx(),
                    cap = StrokeCap.Round
                )
            }
        }
        for (pt in activeTouchPoints) {
            drawCircle(
                brush = Brush.radialGradient(
                    colors = listOf(
                        touchGlowColor.copy(alpha = 0.24f * touchGlowAlpha),
                        touchGlowColor.copy(alpha = 0.06f * touchGlowAlpha),
                        Color.Transparent
                    ),
                    center = pt,
                    radius = haloRadius
                ),
                radius = haloRadius,
                center = pt
            )
            drawCircle(
                color = touchGlowColor.copy(alpha = 0.36f * touchGlowAlpha),
                radius = ringRadius,
                center = pt,
                style = Stroke(width = ringStroke)
            )
        }
    }
}
