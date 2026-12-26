package com.capubridge.companion.arrivals

import android.app.Activity
import android.view.View
import android.widget.TextView
import com.capubridge.companion.R
import com.capubridge.companion.sheet.showIf

/** One question with two answers, below what arrived. */
class OfferRow(activity: Activity) {
    private val row: View = activity.findViewById(R.id.offer)
    private val text: TextView = activity.findViewById(R.id.offer_text)
    private val answers: View = activity.findViewById(R.id.offer_answers)
    private val accept: TextView = activity.findViewById(R.id.offer_accept)
    private val decline: View = activity.findViewById(R.id.offer_decline)

    fun ask(question: String, yes: Int, onYes: () -> Unit, onNo: () -> Unit) {
        text.text = question
        accept.setText(yes)
        accept.setOnClickListener { onYes() }
        decline.setOnClickListener { onNo() }
        answers.showIf(true)
        row.showIf(true)
    }

    fun confirm(answer: String) {
        text.text = answer
        answers.showIf(false)
        row.showIf(true)
    }

    fun hide() = row.showIf(false)
}
