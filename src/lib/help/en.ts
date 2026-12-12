// Help content, English. Topic and hint ids come from tr.ts, so a missing topic is a type error.
// Emphasis: **bold**. No HTML. Button and screen names match locales/en.ts exactly.
import type { HelpPack } from "./types";
import type { HintId, TopicId } from "./tr";

const en: HelpPack<TopicId, HintId> = {
  ui: {
    title: "Help",
    searchLabel: "Search help",
    searchPh: "Search topics, e.g. backup, WhatsApp",
    noResult: "No results for “{q}”. Try another word.",
    topicCount: "{count} topics",
    stepsHeading: "Step by step",
    scenarioHeading: "Example",
    tipLabel: "Tip",
    relatedHeading: "Related topics",
    hintDismiss: "Got it",
    hintMore: "How do I do it?",
    disclaimer: "Aşı Takvimi is a reminder tool and does not give medical advice. Ask your family doctor about anything health-related.",
    back: "Back to topics",
  },

  sections: {
    baslarken: "Getting started",
    asilar: "Vaccines",
    hatirlatmalar: "Reminders",
    paylasim: "Sharing and reports",
    aile: "Family sync",
    fotograf: "Photos and growth",
    yedek: "Backup and privacy",
    sorun: "Troubleshooting",
  },

  topics: {
    "ilk-cocuk": {
      title: "Adding a child and the vaccine schedule",
      summary: "Enter a name and date of birth; the Ministry of Health's 2026 schedule is ready in seconds.",
      steps: [
        "In the bottom menu tap **Children**, then **+ Add child**. On first launch you can also start from the Today screen.",
        "Fill in **Name** and **Date of birth**. If you like, pick a portrait or add a photo later.",
        "Under **Gender**, choose **Girl** or **Boy**. The growth curves are drawn accordingly.",
        "If you have one, choose the person under **Doctor / family doctor**. If not saved yet, tap **Add a new doctor**.",
        "Tap **Create the schedule**. All vaccine dates are calculated automatically from the current Ministry schedule.",
        "If your child has already had vaccines, the next screen asks **Have the vaccines so far been given?** Past vaccines are counted as given; just untick the ones that were not.",
        "Finally the app asks for permission to remind you. Tap **Yes, remind me** and your phone will tell you when a vaccine is due.",
      ],
      scenarios: [
        {
          title: "Defne is 6 months old, vaccine card in hand",
          text: [
            "Ayşe and Murat's daughter Defne is 6 months old. Ayşe opens the app for the first time, taps **Add child**, types “Defne” and picks the date of birth.",
            "After **Create the schedule** the app asks about Defne's past vaccines. Ayşe checks the vaccine card, sees all were given and confirms the list as it is. Had one been missing she would simply have unticked it.",
            "The Today screen now shows Defne's next vaccine and how many days are left.",
          ],
        },
        {
          title: "Two siblings on one phone",
          text: [
            "Elif has two children, Mert and Ada. She adds Mert first, then Ada with **+ Add child** on the **Children** screen. On the Today screen she can switch between them; each child has their own ring and schedule.",
          ],
        },
      ],
      tips: [
        "If you correct the date of birth later, the dates of vaccines not yet given are recalculated; vaccines already given are never touched.",
        "If you are unsure about a vaccine, check the vaccine card or the vaccine list in e-Nabız.",
      ],
    },

    "bugun-halka": {
      title: "The Today screen and the ring",
      summary: "The colours in the ring show which vaccine periods are done, next and late at a glance.",
      steps: [
        "Tap **Today** in the bottom menu. Your child appears in the pupil of the blue evil-eye bead in the middle.",
        "Each slice of the ring around the bead is a vaccine period: a **white** slice is done, **brass** beads mark the next vaccine, a **coral** slice is a late vaccine.",
        "Under the bead you see the next vaccine and how many days are left. Tap **Done** if it was given, or **Enter appointment date** if you booked an appointment.",
        "If a vaccine is late, a separate card appears below. You can record it from there too.",
        "Under **Upcoming** the vaccines of the coming months are listed.",
        "With more than one child, switch with the child picker. Tapping the bead opens that child's full schedule.",
      ],
      scenarios: [
        {
          title: "The morning reminder arrives",
          text: [
            "On his way to work Murat sees the vaccine-day reminder for Defne. In the app, brass beads mark her next vaccine and every other slice is white. There is no coral slice, so nothing is late.",
            "In the evening, after the vaccine, he will tap **Done** on the same screen.",
          ],
        },
        {
          title: "A vaccine is late",
          text: [
            "Ali's family missed an appointment. One slice of the ring has turned coral and a card below says how many days late. That is not blame; it only means “this vaccine is still waiting”. Booking a new appointment with the family doctor and typing it under **Enter appointment date** is enough.",
          ],
        },
      ],
      tips: ["Colours only carry meaning: brass is “next”, coral is “late”. If both appear, there is a next vaccine and a late one."],
    },

    "asi-kaydet": {
      title: "Recording, postponing or skipping a vaccine",
      summary: "When a vaccine is given, record it with date, place and batch number; if it could not be given, enter a new appointment or mark it as not given.",
      steps: [
        "On the Today screen tap **Done**, or in the child's schedule (**Children** › the child's name › **Vaccines**) tap the vaccine. The **Vaccine record** page opens.",
        "Under **Status** choose **Done**, **Postponed** or **Won't be given**.",
        "For **Done**, answer **When was it given?** with Today, Yesterday or **Another date…**. If several vaccines were given at one visit, tick them all under **Given at the same visit**.",
        "If you like, tap **Add details (optional)** and fill in **Where was it given**, **Batch / lot no.** and a note. A batch number cannot be entered while several vaccines are selected.",
        "For **Postponed**, choose a **New appointment date** (In 1 week, In 2 weeks or **Pick a date…**) and tap **Save the new date**. The app also offers to add the new appointment to your phone's calendar.",
        "For **Won't be given**, you can add a note if it was your doctor's decision, then tap **Save**.",
        "If you saved something by mistake, tap **Undo this record** on the same page.",
      ],
      scenarios: [
        {
          title: "Vaccine given, batch number on the card",
          text: [
            "Defne had two vaccines today at the family health centre. Ayşe taps **Done**, picks Today and ticks the second vaccine under **Given at the same visit**. “Save 2 vaccines as done” records both together.",
            "Ayşe also wants the batch number, so she records each vaccine separately, because a batch number cannot be entered while several are selected. Under **Add details** she writes the centre's name and the number from the label.",
          ],
        },
        {
          title: "Child is ill, appointment postponed",
          text: [
            "Mert had a cold on vaccine day, so the family doctor moved the vaccine a week later. Elif chooses **Postponed**, taps **In 1 week** and **Save the new date**. The app will remind her again on the new date.",
          ],
        },
        {
          title: "The doctor decided not to give a vaccine",
          text: [
            "If a doctor says a vaccine should not be given, a parent can choose **Won't be given** and write “doctor advised” in the note. The decision is the doctor's; the app only keeps the record.",
          ],
        },
      ],
      tips: [
        "The date given cannot be in the future or before the date of birth; the app will warn you.",
        "If your child had a fever or other signs after a vaccine, use **Add an after-vaccine note** from the suggestion shown after saving.",
      ],
    },

    telafi: {
      title: "A late dose and the next dose's date",
      summary: "If a dose is given late, the next doses of the same vaccine may move to respect the minimum interval.",
      steps: [
        "Record the late dose as **Done**, with the date it was really given.",
        "Look at the next doses of the same vaccine in the schedule. Where a date moved, you will see the note “Because the previous dose was given late, this is the earliest date this dose can be given.”",
        "That date is the **earliest** the dose can be given; it is not expected sooner.",
        "Check the new date with your family doctor and book accordingly. Reminders are set for the new date.",
      ],
      scenarios: [
        {
          title: "A hexavalent dose was two weeks late",
          text: [
            "Defne's family missed an appointment and the dose was given two weeks late. When Ayşe records it with the real date, she sees “Because the previous dose was given late, this is the earliest date this dose can be given.” under the next dose.",
            "The old date no longer applies: each dose must come a minimum time after the previous one, and the app takes this into account. Ayşe asks the family doctor about the new date and books that day.",
          ],
        },
      ],
      tips: ["Only the next doses of that vaccine are affected; the whole schedule does not shift. Your family doctor decides what to do."],
    },

    "ozel-asi": {
      title: "Vaccines outside the programme (rotavirus, meningitis, flu…)",
      summary: "Add vaccines your doctor recommends that are not in the free national schedule.",
      steps: [
        "In the child's schedule tap **Add another vaccine (rotavirus, meningitis, flu…)** at the bottom.",
        "Pick a suggestion under **Which vaccine?** or type it under **Vaccine name**.",
        "Enter **Number of doses**, **Time between doses** and **Date of first dose** as your doctor said. Under **Dates that will be created** you see a preview.",
        "Tap **Add to schedule**. The vaccines appear under **Other vaccines** in the schedule.",
        "You can record, postpone and share these vaccines just like the others.",
      ],
      scenarios: [
        {
          title: "The doctor recommended a rotavirus vaccine",
          text: [
            "The paediatrician recommended a rotavirus vaccine for Can and Selin's baby Mert and gave the dates. Selin opens **Add another vaccine**, picks Rotavirus, types the number of doses and the first date as the doctor said, and taps **Add to schedule**.",
            "The app does not suggest its own schedule for these vaccines; it only reminds you of the dates you entered.",
          ],
        },
      ],
      tips: [
        "Dates of these vaccines are as you entered them; they do not change when the Ministry schedule is updated.",
        "For the flu vaccine reminder every October, see **Reminders: notifications, alarm, calendar, flu**.",
      ],
    },

    "enabiz-aktar": {
      title: "Importing the e-Nabız vaccination card",
      summary: "Choose the card PDF you downloaded from e-Nabız; given vaccines are saved without typing them one by one.",
      steps: [
        "In e-Nabız, open your child's Vaccination Schedule page and download the Electronic Vaccination Card as a PDF.",
        "In the app, go to **Children** › the child's name › **Vaccines** and tap **Import from e-Nabız vaccination card** at the end of the list. If you have just added the child, the same option is on the **Have the vaccines so far been given?** screen.",
        "Tap **Choose PDF** and pick the file you downloaded. The file is read only on your phone and is not sent anywhere.",
        "The preview groups the vaccines: **Will be marked as given**, **Will be added as other vaccines**, **Saved with a different date** and **Already saved**. Untick any row you do not want.",
        "If the birth date on the card differs from your child's, you see a warning: you may have picked another child's card.",
        "Tap **Import**. The vaccines are saved with the dates on the card, with the note “Imported from the e-Nabız vaccination card.”",
      ],
      scenarios: [
        {
          title: "An older child vaccinated on the old schedule",
          text: [
            "Emir was born in 2013. The schedule was different then: a five-in-one vaccine, three hepatitis B doses, four pneumococcal doses. His father downloads the card from e-Nabız and gives it to the app.",
            "In the preview the five-in-one doses are matched to the combined-vaccine rows of today's schedule. The 2nd and 3rd hepatitis B doses have no place in today's schedule, so they appear under **Will be added as other vaccines**. His father accepts everything; Emir's history is complete in seconds.",
            "On the card the Td vaccine is shown as due with a “!”. The app does not import it: it is already in the schedule and will be reminded when the time comes.",
          ],
        },
        {
          title: "One date was saved differently",
          text: [
            "Zeynep saved her daughter's MMR vaccine with the next day's date. When she imports the card, this row comes under **Saved with a different date**, unticked. She trusts the e-Nabız date and ticks the row to correct the record.",
          ],
        },
      ],
      tips: [
        "Importing the same card twice does not duplicate records; what was imported before appears as **Already saved**.",
        "The app does not verify the document; it only reads the text in the PDF. A photo or screenshot of the card cannot be read; choose the PDF downloaded from e-Nabız.",
      ],
    },

    "takvim-guncelleme": {
      title: "If the Ministry changes the schedule",
      summary: "An app update adapts existing children; vaccines already given are never touched.",
      steps: [
        "When the Ministry changes the schedule, the change comes with an app update. Just update the app from the store.",
        "After the update a **Vaccine schedule updated** card appears on the Today screen. Tap **See details**.",
        "The summary lists **Added vaccines**, **Vaccines with a new date** and, if any, **Vaccines not in the current schedule**.",
        "Doses already given are never changed or deleted. Records of vaccines not in the current schedule are kept; only a note is added.",
        "Read the notice in the summary: for the new dates, **ask your family doctor**. When you have read it, tap **Got it, close**.",
      ],
      scenarios: [
        {
          title: "A small card after the update",
          text: [
            "After updating, Murat sees a new card on the Today screen. The summary says one of Defne's vaccine dates has moved. No dose already given has changed. Murat reads it, closes the card, and asks about the new date at the next family doctor visit.",
          ],
        },
      ],
      tips: ["You can see the schedule version under **Settings** › **About** on the **Vaccine schedule version** line."],
    },

    bildirimler: {
      title: "Reminders: notifications, alarm, calendar, flu",
      summary: "Notifications on and before the vaccine day, an optional alarm, adding to your calendar and a flu reminder every October.",
      steps: [
        "Open **Settings** › **Notifications**. If permission is off, tap **Allow** (or **Turn on reminders** on the Today screen).",
        "Under **How many days before should we remind you?** choose Only on the vaccine day, 1 day, 3 days or 1 week before. Also set the **Notification time**.",
        "Under **Repeat when overdue** choose how often a gentle reminder is sent for a late vaccine (every 3 days, once a week or off).",
        "On iPhone (iOS 26 or later), **Vaccine day alarm** sets an alarm on the vaccine morning that rings even in silent mode. If alarm permission was not given, grant it in Settings > Aşı Takvimi on your iPhone.",
        "From the suggestion after you enter a new appointment, or the **Add to calendar** button, you can also add the vaccine to your phone's calendar.",
        "Turn on **Flu vaccine reminder every October** to get a reminder each October for children older than 6 months.",
        "If you do not want the vaccine name on the lock screen, turn on **Hide content in notifications** in **Settings**.",
      ],
      scenarios: [
        {
          title: "Three layers for a forgetful morning",
          text: [
            "Kemal is afraid of missing Ali's vaccine day. He sets reminders to 3 days before, the time to 09:00, and turns on the vaccine day alarm on his iPhone. He is told three days ahead and again on the morning; the alarm rings even when the phone is silent.",
          ],
        },
        {
          title: "October arrives",
          text: [
            "Zeynep had turned on the flu reminder. In October a notification arrives. Whether the vaccine is given is the doctor's decision: Zeynep asks the family doctor and, if it is given, records it with **Add another vaccine**.",
          ],
        },
      ],
      tips: ["If your phone silently blocks reminders, see **Notifications do not arrive**."],
    },

    kisayollar: {
      title: "Widgets, voice commands and language",
      summary: "The home-screen widget, Siri and Android shortcuts, and three languages.",
      steps: [
        "Add the Aşı Takvimi widget to your home screen: press and hold an empty spot and pick Aşı Takvimi from the widget list. It shows the next vaccine or a late one; tapping it opens the Today screen.",
        "On iPhone, call the app by name to Siri. The phrases are in Turkish: “Aşı Takvimi sıradaki aşı” (next vaccine) or “Aşı Takvimi ile Defne için sıradaki aşı”. Siri tells you the child's name and the next vaccine.",
        "On Android, press and hold the app icon; the shortcuts **Sıradaki aşı** (next vaccine) and **Aşı kaydet** (record a vaccine) appear. You can also open the app by telling your voice assistant (Gemini or Google Assistant) “Open Aşı Takvimi”. Which assistant answers is set in your phone’s settings, under **Default apps** › **Digital assistant**.",
        "A voice command never saves anything by itself: “Aşı kaydet” only opens the record page, and you tap **Save** yourself.",
        "To change the language, open **App language** in **Settings** and choose System, Türkçe, English or العربية. Arabic reads right to left.",
      ],
      scenarios: [
        {
          title: "A parent with full hands",
          text: [
            "Murat is holding the baby and says “Siri, Aşı Takvimi sıradaki aşı”. Siri tells him Defne's next vaccine. He does not have to touch the phone.",
          ],
        },
        {
          title: "Changing the language",
          text: [
            "Defne's grandmother Amira, who speaks Arabic, wants to use the app in her language. She sets **App language** to العربية in **Settings**. Vaccine names stay in their original Turkish with a short Arabic explanation, so they are easy to match with the vaccine card and what the nurse says.",
          ],
        },
      ],
      tips: ["If you use a voice assistant, what you say goes to Apple or Google. The app only gives the assistant the child's name and the next vaccine."],
    },

    rapor: {
      title: "Report, vaccine card and sending to a doctor",
      summary: "Send the vaccine history to your doctor or partner by WhatsApp, email, SMS or as a PDF vaccine card.",
      steps: [
        "In the child's schedule tap **Report and share**.",
        "Under **Report options** set **Include planned vaccines** and **Include place, batch no. and notes** as you like; see the result under **Preview**.",
        "Choose a recipient: for a saved doctor, the WhatsApp, Email or SMS button goes straight to that person. Or use **Share on WhatsApp** and **Share with other apps** under **Share without choosing a recipient**.",
        "Use **Copy** to put the text on the clipboard and paste it wherever you like.",
        "To add a doctor, tap the **add a doctor** link in the report and enter name, phone, email and a note on the **Add doctor** page.",
        "For a printed document, tap **Vaccine card (PDF)** on the child's **Vaccine card** tab; an A4 PDF is prepared.",
      ],
      scenarios: [
        {
          title: "Before a check-up",
          text: [
            "Can wants to send Mert's vaccine history to the family doctor before the check-up. He opens **Report and share**, picks the doctor as recipient and taps the WhatsApp button. The message goes to the doctor's number ready-made; Can only presses send.",
          ],
        },
        {
          title: "A card to print",
          text: [
            "A nursery needs a printed card. Zeynep prepares **Vaccine card (PDF)** on the **Vaccine card** tab and sends it to a neighbour with a printer. The card says at the bottom that it is a record kept by the parent and does not replace the official vaccine card.",
          ],
        },
      ],
      tips: [
        "The report contains your child's health information; share it only with people you trust.",
        "The report is not an official document; for the official record use e-Nabız.",
      ],
    },

    "aile-eslesme": {
      title: "Pair with your partner once",
      summary: "Put the two phones side by side: one shows a QR code, the other scans it or types the 24-character code.",
      steps: [
        "Both parents should be in the same place. On the first phone open **Settings** › **Family sync**, type **Name of this phone** (e.g. “Ayşe's phone”) and tap **Create a family**.",
        "Tap **Show invite code**. A QR code and a 24-character code appear.",
        "On the second phone open the system camera and point it at the QR code; Aşı Takvimi opens and asks “Do you want to join this family?” If you cannot scan, open **Join a family**, type the code under **Family code** and tap **Check the code**.",
        "Check that the **family fingerprint** on both screens is the same, then tap **Yes, join**.",
        "Tap **Send the first file** and send your first file; your partner sends theirs too. How to send and open files is in the next topic.",
      ],
      scenarios: [
        {
          title: "After dinner, side by side",
          text: [
            "Ayşe and Murat sit next to each other on the sofa. Ayşe opens **Create a family** on her phone, types a name and taps **Show invite code**. Murat points his camera at the QR code, Aşı Takvimi opens and asks whether he wants to join. The fingerprint is the same on both screens: Murat taps **Yes, join**.",
            "The pairing is done once. After that they send changes to each other as files.",
          ],
        },
      ],
      tips: [
        "Do not send the code in a message and do not take a screenshot. Anyone who knows the code can read your children's records; show it only to your partner, in person.",
        "A phone can belong to only one family; to join another, first tap **Leave the family**.",
      ],
    },

    "aile-gonder-ac": {
      title: "Send changes and open a received file",
      summary: "After a change, send the encrypted file by WhatsApp; your partner opens it and taps Apply.",
      steps: [
        "You recorded a vaccine or made another change. Tap **Send** in the “Your partner has not seen … changes” strip, or tap **Send changes** on the **Family sync** screen.",
        "The phone prepares an encrypted .asitakvimi file. In the share menu choose **WhatsApp** and your partner. If there are many photos the file is split into parts; send them all in order.",
        "Your partner opens the file in WhatsApp. **On Android**, tap the file and choose **Aşı Takvimi** under **Open with**. **On iPhone**, tap the file, tap **Share** and choose **Aşı Takvimi**.",
        "Aşı Takvimi shows a preview: who it is from and what will change. Tap **Apply**. If you change your mind tap **Discard**; nothing changes.",
        "After applying, if you also have changes your partner has not seen, the app says so. Tap **Send back** to send yours too.",
      ],
      scenarios: [
        {
          title: "Defne's vaccine: Ayşe sends",
          text: [
            "Ayşe recorded one of Defne's vaccines. She taps **Send changes** and sends the file to Murat by WhatsApp. Murat uses Android, so he taps the file and chooses **Aşı Takvimi** under **Open with**. The preview shows that Defne's vaccine was given; Murat taps **Apply**.",
          ],
        },
        {
          title: "Both made changes the same day",
          text: [
            "That evening Murat had also measured and recorded Defne's length. After applying Ayşe's file, the screen says Ayşe has not seen his change. Murat taps **Send back**, and Ayşe sees the measurement on her phone too.",
          ],
        },
      ],
      tips: [
        "On iPhone, if the file does not open directly, use **Share** after tapping it.",
        "Applying the same file twice is harmless: the changes are skipped as already there.",
      ],
    },

    "aile-birlestir": {
      title: "The same child, photos, leaving the family",
      summary: "If both phones have the same child, merge them; photos travel as smaller copies; your records stay even if you leave.",
      steps: [
        "After pairing, when the first file is applied, if both phones have the same child you are asked **Same child?**",
        "If it is the same child tap **Same child, merge**; if they are two different children tap **Different children**. After merging, the vaccine records are gathered in one schedule.",
        "Photos go to your partner as smaller copies; the original full-resolution photo stays on your phone.",
        "Deleting is synced too: a record deleted on one phone stays deleted on the other.",
        "To remove a partner from the list tap **Remove partner**. For your own phone to leave the family tap **Leave the family**: the family key is deleted and syncing stops, but your children's records stay on this phone.",
      ],
      scenarios: [
        {
          title: "Defne is on both phones",
          text: [
            "Ayşe and Murat had each added Defne earlier. After pairing, the app says the Defne on Murat's phone and the Defne on Ayşe's phone may be the same child. Both tap **Same child, merge**; now there is one Defne schedule, the same on both phones.",
          ],
        },
        {
          title: "A new phone",
          text: [
            "Murat bought a new phone. On the old one he taps **Leave the family**; the records stay on the old phone. On the new one he restores the encrypted backup and pairs with his partner again.",
          ],
        },
      ],
      tips: ["Removing a partner from the list does not change the family key. To cut off syncing completely, all phones must leave the family and create a new one."],
    },

    fotograf: {
      title: "Photos: vaccine card album, label, portrait",
      summary: "Scan the paper vaccine card, photograph a vaccine label and show your child's photo in the ring.",
      steps: [
        "Open the child's **Vaccine card** tab. Use **Scan** to photograph the paper card, or **Choose from gallery** to add existing photos.",
        "Tap a photo to enlarge it; you can zoom with two fingers. Use **Delete photo** to remove it.",
        "In a vaccine record, tap **Add a label photo** to photograph the vial label (batch number).",
        "For the child's portrait, edit the child and tap **Use a photo**. The photo replaces the baby drawing in the ring on the Today screen. To take it away tap **Remove photo**.",
        "Photos are not uploaded to the internet; they stay on your phone and, if family sync is on, on your partner's phone.",
      ],
      scenarios: [
        {
          title: "So the paper card is never lost",
          text: [
            "Zeynep photographs every page of Ali's paper vaccine card with **Scan**. If the card is ever lost, the photos are on her phone; since family sync is on, a smaller copy also goes to Kemal's phone.",
          ],
        },
      ],
      tips: ["Photos sent to your partner are smaller copies; the original full-size photo stays only on the phone that took it."],
    },

    buyume: {
      title: "Growth: weight, length, head circumference",
      summary: "Enter measurements and follow them on WHO percentile curves. The child's gender must be set.",
      steps: [
        "Open the child's **Growth** tab.",
        "If no curves appear, it says “The child's sex is needed to show percentile curves.” Tap **Edit child to set sex** and choose **Girl** or **Boy**.",
        "Tap **Add measurement**. Pick the **Measurement date** and fill in at least one of **Weight (kg)**, **Length (cm)** and **Head circumference (cm)**. You can use a comma or a dot.",
        "Use **Measure** to switch between weight, length and head circumference. The child's measurement appears on the WHO bands for the 3rd, 15th, 50th, 85th and 97th percentiles.",
        "To edit or delete a measurement, tap its row under **Measurements**.",
      ],
      scenarios: [
        {
          title: "After every check-up",
          text: [
            "After Mert's check-up Selin types the weight and length the doctor gave. As months are added she sees which band the measurements follow.",
            "If a measurement falls outside the bands, the app suggests talking to the family doctor. Selin takes this not as a diagnosis but as a note to ask the doctor.",
          ],
        },
      ],
      tips: ["Percentiles are for information only; a single measurement proves nothing. Ask your family doctor to interpret them."],
    },

    "asi-sonrasi": {
      title: "After-vaccine log and the safety box",
      summary: "Note fever and signs after a vaccine; it helps when you talk to the doctor. If you are worried, do not wait.",
      steps: [
        "Open the child's **After vaccine** tab. You can also come from the suggestion shown right after recording a vaccine.",
        "Tap **Add an after-vaccine note**. Fill in **Date**, **Temperature (°C)** and **Signs** (redness, swelling, fussiness…); choose the **Related vaccine** and add a note.",
        "Save. Notes appear in the list; tap **Edit note** to change one.",
        "Read the safety box on the page: if there is a high fever, a seizure, difficulty breathing, a widespread rash or anything that worries you, **go to a health facility straight away or call 112.**",
      ],
      scenarios: [
        {
          title: "A mild fever in the evening",
          text: [
            "Defne is fussy in the evening after her vaccine. Ayşe measures her temperature and types 37.8, ticks fussiness and picks the **Related vaccine**. When she calls the family doctor the next day, the record is at hand.",
            "This app does not suggest medicine or doses. Asking the doctor about anything that worries you is always best.",
          ],
        },
      ],
      tips: ["Notes are not uploaded to the internet; they stay on your phone and, if family sync is on, on your partner's phone."],
    },

    yedek: {
      title: "Encrypted backup",
      summary: "A password is required, and if it is forgotten the backup can never be opened. Write it down somewhere safe.",
      steps: [
        "Open **Settings** › **Back up and restore**.",
        "Tap **Create a backup** and type the **Backup password** twice. Watch the strength indicator; at least 8 characters are needed.",
        "Tap **Save / share the encrypted backup** and save the file to your email, a cloud folder or your computer.",
        "On the new phone tap **Restore from a backup**, **Continue** and **Choose file and restore**, pick the file and enter the password. This replaces the data currently on that phone.",
        "Write the password down. **If you forget it, the backup cannot be opened and there is no way to recover it.**",
      ],
      scenarios: [
        {
          title: "Changing phones",
          text: [
            "Kemal is getting a new phone. On the old one he taps **Create a backup**, sets a password and taps **Save / share the encrypted backup**, sending the file to his own email. He stores the password in a password manager. On the new phone he picks the file and enters the password; all of Ali's records come back.",
          ],
        },
      ],
      tips: [
        "Family sync is not a substitute for a backup. Back up regularly; the backup screen shows when the last one was made.",
        "The phone's automatic cloud backup is off for this app; a backup goes only where you choose.",
      ],
    },

    "gizlilik-saglik": {
      title: "Privacy and the health notice",
      summary: "No server, no account, no internet: your information stays on your phone. The app gives no medical advice.",
      steps: [
        "Aşı Takvimi is free, has no ads, needs no account and works offline.",
        "No data is sent to a server. Sharing happens only by your own hand, as a report or an encrypted file you choose to send.",
        "Family sync is optional; if you turn it on, the encrypted file goes only to your partner's phone. While it is off, nothing leaves your phone.",
        "For the full text see **Settings** › **Privacy policy**, and for the health notice **Settings** › **Health warning**.",
        "The app is a reminder tool. The timing of vaccines may change depending on your child's health; ask your family doctor about dates, and the official records and the vaccine card come first.",
      ],
      scenarios: [
        {
          title: "Where is my information?",
          text: [
            "Ayşe wonders whether her child's health information is uploaded anywhere. She opens **Settings** › **Privacy policy** and reads that data stays on the phone only. When she wants to send Defne's report to the doctor, she does it herself with **Report and share**.",
          ],
        },
        {
          title: "A fever rises",
          text: [
            "If your child's fever rises after a vaccine, contact a doctor first instead of taking notes in the app: for a high fever, difficulty breathing or anything that worries you, go to your family doctor or a health facility straight away, and call 112 if needed.",
          ],
        },
      ],
      tips: ["If you use a voice assistant, what you say goes to Apple or Google; the app gives the assistant only the child's name and the next vaccine."],
    },

    "sorun-bildirim": {
      title: "Notifications do not arrive",
      summary: "First check notification permission, then battery saving on Android.",
      steps: [
        "Open **Settings** › **Notifications**. If it does not say “Notifications are allowed”, tap **Allow**. If permission was refused, the **Notification settings** button on the Today screen takes you to the phone's settings; turn notifications on for Aşı Takvimi there.",
        "Check that the phone is not in silent, Do Not Disturb or a focus mode.",
        "**On Android**: go to Settings > Apps > Aşı Takvimi > Battery and choose “Unrestricted”. On some phones you also need to allow the app to run in the background or start automatically.",
        "**On iPhone**: check Settings > Notifications > Aşı Takvimi is on. For the alarm, grant alarm permission in Settings > Aşı Takvimi.",
        "In **Settings** › **Notifications** check the **Notification time**; no reminder comes for a vaccine already given.",
      ],
      scenarios: [
        {
          title: "Battery saving swallowed the reminder",
          text: [
            "No notifications arrive on Elif's Android phone. Permission is on, but battery saving puts the app to sleep. Elif goes to Settings > Apps > Aşı Takvimi > Battery and picks “Unrestricted”; from the next day the notifications come.",
          ],
        },
      ],
      tips: ["Whether or not a notification arrives, the Today screen always shows the next and any late vaccine."],
    },

    "sorun-dosya": {
      title: "The file in WhatsApp will not open",
      summary: "If Aşı Takvimi does not appear when you tap the file, try the following.",
      steps: [
        "**On Android** tap the file and choose **Aşı Takvimi** under **Open with**. If the list does not appear, download the file and open it from the phone's Files app.",
        "**On iPhone** tap the file, tap **Share** and choose **Aşı Takvimi**.",
        "Make sure the app is installed and up to date; if the file was made with a newer version, a warning asks you to update.",
        "If you see “This file belongs to another family”, make sure both phones were paired with the same family code.",
        "The file may be damaged: ask your partner to send it again. You can also send it by email.",
      ],
      scenarios: [
        {
          title: "Not in the “Open with” list",
          text: [
            "Kemal taps the file Zeynep sent, but Aşı Takvimi is not in the list. He downloads the file from WhatsApp, finds it in the phone's Files app and picks Aşı Takvimi with **Open with**. The preview opens; he taps **Apply**.",
          ],
        },
      ],
      tips: ["When Aşı Takvimi opens, a preview comes first; nothing on your phone changes until you tap **Apply**."],
    },

    "sorun-es": {
      title: "My partner's changes do not show",
      summary: "Syncing is not automatic: changes travel as a file and do not appear until it is opened and you tap Apply.",
      steps: [
        "Ask your partner whether they tapped **Send changes** and sent you the file after making the change.",
        "Make sure you opened the file and tapped **Apply** in the preview; opening it is not enough.",
        "On the **Family sync** screen look at your partner's row: it says Up to date or how many changes were not sent.",
        "If the file was split into parts, open all of them.",
        "Both phones must belong to the same family: the same **family fingerprint** should appear on both under **Family sync**.",
        "If it still does not show, the child may have been saved separately on each phone: when **Same child?** appears, choose **Same child, merge**.",
      ],
      scenarios: [
        {
          title: "The file arrived but the vaccine looks undone",
          text: [
            "Murat knows Ayşe recorded the vaccine, but on his phone it still looks undone. He finds Ayşe's file in WhatsApp, opens it, sees the preview and realises he has not yet tapped **Apply**. After he does, the vaccine shows as done.",
          ],
        },
      ],
      tips: ["If both of you made changes, the app suggests **Send back**, so both phones end up the same."],
    },

    "sorun-parola": {
      title: "I forgot my backup password",
      summary: "The honest answer: the password cannot be recovered and that backup cannot be opened. The way forward is a new backup.",
      steps: [
        "First try everywhere you might find it: your notebook, your password manager, the usual passwords you used that day. Mind capital letters and spaces.",
        "Because the backup is encrypted, there is no way for the app, the developer or anyone else to open it. There is no password reset or recovery.",
        "If the data is still on your phone, make a new backup with a new password under **Settings** › **Back up and restore** › **Create a backup**, and this time write the password somewhere safe.",
        "If the data was only in the old backup, you will need to add the children again and mark past vaccines. If family sync is on, your partner's phone still has the records; they can send them back with **Send changes**.",
      ],
      scenarios: [
        {
          title: "The old backup would not open",
          text: [
            "Elif wants to restore an old backup but cannot remember the password. Every attempt fails. Luckily Mert's information is still on her phone: she makes a new backup with **Create a backup** and this time writes the password somewhere safe.",
          ],
        },
      ],
      tips: ["Do not keep the password in the same place as the backup file; a password manager, or paper kept somewhere safe, is a good choice."],
    },

    "sorun-dogum": {
      title: "I entered the wrong date of birth",
      summary: "The date of birth can be corrected; dates of vaccines not yet given are recalculated and given ones are kept.",
      steps: [
        "Open the child under **Children** and tap **Edit**.",
        "Correct the **Date of birth**. The form shows “If the date of birth changes, the dates of vaccines not yet given are recalculated.”",
        "Save. The dates of vaccines not yet given are updated to the new date of birth.",
        "Take a look at doses already recorded as given and check that the dates they were given are right. If needed open the record and fix it, or tap **Undo this record**.",
        "If family sync is on, send the change to your partner with **Send changes**.",
      ],
      scenarios: [
        {
          title: "Day and month swapped",
          text: [
            "Murat typed Defne's date of birth as 11.03 instead of 3.11. He notices as a vaccine day nears. He opens **Edit**, corrects the date and saves. The dates of future vaccines change; Murat compares them with the family doctor.",
          ],
        },
      ],
      tips: ["You do not need to delete and re-add the child; deleting also deletes all the vaccine records."],
    },
  },

  hints: {
    "hint.firstChild": "Just enter a name and date of birth: the Ministry of Health's 2026 schedule is prepared automatically. You mark past vaccines in the next step.",
    "hint.ring": "In the ring, a white slice is a vaccine period that is done, brass beads are the next one, and a coral slice is a late one. Tap the bead to open the child's full schedule.",
    "hint.recordDose": "When a vaccine is given, record its date, place and batch number. If the appointment moved, choose **Postponed** and enter the new date.",
    "hint.catchUp": "When a dose is given late, the next doses may move to respect the minimum interval. Check the new date with your family doctor.",
    "hint.customVaccine": "Add vaccines outside the programme, such as rotavirus or meningitis, with the dates your doctor recommends; the app does not suggest its own schedule for them.",
    "hint.report": "You can send the report straight to a saved doctor. It contains your child's health information; share it only with people you trust.",
    "hint.growthGender": "The child's gender is needed to show percentile curves. Choose Girl or Boy on the edit screen.",
    "hint.afterVaccine": "Note any fever and signs you see after a vaccine here. If you are worried, do not wait: go to a health facility straight away or call 112.",
    "hint.photoAlbum": "Photograph the pages of the paper vaccine card with Scan; even if the card is lost, it stays on your phone.",
    "hint.familyPairing": "To pair, put the two phones side by side: one shows the QR code, the other scans it with the camera. Do not send the code in a message.",
    "hint.syncFirstFile": "How do I open the file? On Android, tap the file in WhatsApp and choose Aşı Takvimi under Open with. On iPhone, tap the file, tap Share and choose Aşı Takvimi.",
    "hint.syncSendBack": "If you also have changes your partner has not seen, tap Send back so both phones match.",
    "hint.backupReminder": "A backup password is required, and if it is forgotten the backup cannot be opened. Write it somewhere safe; family sync is not a substitute for a backup.",
    "hint.notifBattery": "On Android, if reminders do not arrive, set Aşı Takvimi to “Unrestricted” in the battery settings.",
    "hint.voice": "You can tell Siri “Aşı Takvimi sıradaki aşı”. A voice command never saves anything by itself.",
    "hint.voiceAndroid": "You can tell Gemini or Google Assistant “Open Aşı Takvimi”. You choose which assistant answers in your phone’s settings. A voice command never saves anything by itself.",
  },
};

export default en;
