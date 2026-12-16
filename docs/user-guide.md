# DrOryx User Guide

Welcome. This guide teaches you to use DrOryx in your daily clinic work.

- Read **Part 1** first. Everyone needs it.
- Then read **your role chapter** in Part 2. That is the work you will do every day.
- Keep **Part 3** open when something goes wrong.

Buttons and fields are written like this: **"Search"**, **"Add walk-in to queue"**.
Names, patient numbers and amounts in examples are not real. They only show you what to type.

> **Trainers:** practice exercises are in [Chapter 12](#chapter-12--practice-exercises-for-training).
> Do not create fake patients in the live clinic data. Ask the Administrator
> where to practise, or practise on a training copy of the app.

## Contents

- [Part 1 — Start here (everyone)](#part-1--start-here-everyone)
  - [1.1 What DrOryx is](#11-what-droryx-is)
  - [1.2 Two different "roles" — do not mix them up](#12-two-different-roles--do-not-mix-them-up)
  - [1.3 Logging in and out](#13-logging-in-and-out)
  - [1.4 The screens](#14-the-screens)
  - [1.5 One patient's day](#15-one-patients-day-the-main-workflow)
  - [1.6 Words you will see](#16-words-you-will-see)
  - [1.7 Numbers you will see](#17-numbers-you-will-see)
- [Part 2 — Your guide by role](#part-2--your-guide-by-role)
  - [Which screens can I see?](#which-screens-can-i-see)
  - [Chapter 4 — Administrator](#chapter-4--administrator)
  - [Chapter 5 — Reception](#chapter-5--reception)
  - [Chapter 6 — Clinician](#chapter-6--clinician)
  - [Chapter 7 — Nurse](#chapter-7--nurse)
  - [Chapter 8 — Pharmacy](#chapter-8--pharmacy)
  - [Chapter 9 — Laboratory](#chapter-9--laboratory)
  - [Chapter 10 — Billing](#chapter-10--billing)
  - [Chapter 11 — No app access](#chapter-11--no-app-access)
- [Chapter 12 — Practice exercises for training](#chapter-12--practice-exercises-for-training)
- [Part 3 — Daily checklists, gotchas and problems](#part-3--daily-checklists-gotchas-and-problems)
- [Appendix A — Cheat sheets](#appendix-a--cheat-sheets)
- [Appendix B — Messages you may see](#appendix-b--messages-you-may-see)

---

# Part 1 — Start here (everyone)

## 1.1 What DrOryx is

DrOryx is the clinic computer system. It keeps:

- patient records,
- today's queue and appointments,
- vitals, consultation notes and diagnoses,
- laboratory tests and results,
- medicines and stock,
- invoices and payments.

There is **one main computer** that keeps all the data. We call it the
**host computer**. Other computers connect to it and see the same patients,
the same queue and the same stock. A change made at reception shows up in
consultation, pharmacy, laboratory and billing when those screens refresh
(lists refresh by themselves every few seconds — or click **"Refresh"**).

Think of it like this:

- **Host computer** — the filing cabinet and the register book. It keeps everything.
- **Client computers** — the desks. They ask the host: "show me this patient",
  "add this patient to the queue", "record this payment".

Because of this:

- Only the host computer needs to stay on for others to work.
- If the host is off or disconnected, client computers show **Disconnected**.
  They cannot save new work until the host is back. Do not start a second,
  paper copy of the queue and type it in later — errors will happen.
- If you work on one computer only, that computer can be both the host and
  your desk. This is called **Standalone** (see 1.2).

Money in DrOryx is in **Uganda shillings (UGX)**. Always type whole
shillings — no commas, no decimal points. For example type `5000`, not `5,000`.

## 1.2 Two different "roles" — do not mix them up

The word "role" is used for two different things. This confuses many people.

### A. The computer's role — chosen once

The first time you open DrOryx on a computer, it asks:
**"How will this computer be used?"** Pick one:

1. **Host computer** — *"This computer keeps the data and shares it with
   other computers on the network."* Choose this on **one** computer only —
   the main clinic computer that stays on.
2. **Just me** (Standalone) — *"Use the app only on this computer. Nothing
   is shared and no network is needed."* Choose this for a single-computer
   clinic, or a computer that must never share.
3. **Connect to a host computer** — *"Another computer is the host. Find it
   below and pair once — after that this app reconnects by itself."*
   Choose this on reception, consultation, pharmacy and laboratory computers.

After you choose, the app remembers it. You will not see this screen again
unless someone changes it in **Network**.

**Pairing** means: this computer asks the host, "May I connect?", and the
host says yes with a 6-digit code. The code is shown on the host for
**2 minutes**. On the client computer:

1. Go to **Network → Find the host computer**. Your clinic host appears in
   the list by itself. Click it. (No host in the list? Type the host address
   shown on the host computer, then click **"Use this address"**.)
2. On the host computer, an administrator clicks **"Allow a new computer"**
   under **Network**. A 6-digit code appears.
3. On this computer, type the code in **Pairing code** and click **"Connect"**.
4. Done. From now on this computer reconnects to the host by itself.

Pairing connects **computers**, not people. People still log in with their
own name every day (see 1.3). Finding the host on the network is **not**
permission to connect — the pairing code is the permission.

To change a computer's role later: open **Network**. You will see
**"Share with other computers"** (Standalone → Host),
**"Use standalone (stop sharing)"** (Host → Standalone),
**"Disconnect from host"** and **"Choose a different setup…"**.
Only an administrator should change these. Changing the host computer's
role disconnects every other computer, so warn everyone first.

> **Gotcha:** there must be exactly **one host** for the clinic's data.
> Never make two computers "Host" for the same clinic, and never copy the
> data file around by hand. If you are not sure which computers are host
> and which are clients, ask the Administrator.

### B. Your login role — chosen when you log in

Your role decides which screens you may use: Reception, Nurse, Clinician,
Pharmacy, Laboratory, Billing, Administrator, or No app access.
The Administrator creates your login and picks your role
(see [Chapter 4 — Administrator](#chapter-4--administrator)).

Your login role and your computer's role have nothing to do with each other.
For example: the reception computer is a **client** (computer role), and
Sarah logs in there as **Reception** (login role).

## 1.3 Logging in and out

Every person logs in with their **own** login. Never share a login, a PIN
or a password with another person. The system records who did each action.

**To log in:**

1. On the **"Who's working?"** screen, click **your name tile**.
   Your name and role appear on the right.
2. Enter your PIN or password:
   - **PIN** (most roles): use the number pad on the screen, or type the
     digits on your keyboard. A PIN is 4–8 digits. When you have typed
     8 digits, the app logs you in by itself. Shorter PINs: click **"Log in"**.
     Use **Clear**/backspace to remove digits.
   - **Password** (Administrator and Billing only): type it in the
     **Password** field, then click **"Log in"** (or press Enter).
     Click **"Show"** to see what you typed, **"Hide"** to hide it again.
3. If a red message appears, read it carefully:
   - *"invalid username or credential"* — the name or the PIN/password is
     wrong. The app does not say which one. Check you clicked **your own**
     name tile, then try again slowly.
   - *"account locked for a few minutes after too many wrong tries"* —
     after 5 wrong tries the login is locked for about 15 minutes.
     **Stop trying.** Wait, or ask an Administrator to reset your credential
     (a reset also unlocks the login at once).
   - *"session expired or invalid — please log in again"* — your login
     session ended (sessions last up to 24 hours, and end when the
     Administrator resets your credential or deactivates you).
     Simply log in again.

**First login with a new or reset credential:** an Administrator gives you
a temporary PIN or password. When you log in with it, the app shows
**"Set a new PIN"** or **"Set a new password"**. Type the temporary one in
**Temporary credential**, choose your own in **New PIN** / **New password**,
and click **"Save and continue"**. From then on, only you know your credential.

**To log out:** click your avatar (the circle with your initials) at the
top right, then click **"Log out"**. Always log out when you leave the
computer — especially on shared computers and in Billing.

## 1.4 The screens

The left sidebar lists the screens you may use. If a screen is missing
from your sidebar, your role cannot use it. That is by design — see the
table at the start of Part 2. **Overview**, **Network** and **Settings**
are open to every signed-in role.

| Screen (sidebar) | What it is for |
|---|---|
| **Overview** | Today at a glance: who is waiting, who is in consultation, what needs attention |
| **Patients** | Search a patient, register a new one, book appointments, open old visits |
| **Queue** | Today's queue and today's appointments: call, start, check in |
| **Consultation** | One visit: vitals/triage, SOAP note, diagnoses, labs, prescription |
| **Pharmacy** | Medicines to dispense, stock levels, receiving stock |
| **Laboratory** | Lab orders, samples, results, verified reports |
| **Billing & Finance** | Invoices and payments |
| **Accounts** | Company/client accounts (schools, companies) and their statements |
| **Staff** | Staff records (people, job titles, salaries) — Administrator only |
| **Payroll** | Monthly pay: PAYE, NSSF, take-home — Administrator only |
| **Users** | Login accounts: create, reset, activate/deactivate — Administrator only |
| **Network** | This computer's setup, pairing, paired computers |
| **Settings** | Screen appearance, zoom, export/import patients, database backup |

Useful habits on every screen:

- **Read the message bar** at the top after you click anything. It says
  what happened, for example *"Patient added to today's queue."* or
  *"Payment recorded — receipt RCP-2026-00107."* If something failed, the
  message tells you why.
- **Search boxes search as you type.** You do not always need to click
  **"Search"**. The **"Refresh"** button reloads the newest data
  (other computers' changes appear by themselves too).
- Clicking a **name or number** (blue link) opens that record on the right.
  The **"Open"** / **"Details"** button on a row does the same thing.
- A red **⚠** next to a name means an **allergy** is recorded. Always look.
- If your window is narrow, the screen stacks top-to-bottom instead of
  side-by-side. Nothing is lost — just scroll down.

## 1.5 One patient's day (the main workflow)

Almost everything in the clinic follows this order:

1. **Find or register the patient** — Patients. (Returning patient? Search
   first: name, patient number or phone number.)
2. **Add to today's queue** — walk-in, or an appointment checked in.
3. **Nurse records vitals** — Consultation → Vitals / triage.
4. **Clinician sees the patient** — SOAP note, ICD-10 diagnoses.
5. **Maybe labs** — clinician orders tests → Laboratory records the sample,
   enters and verifies results → clinician reads the results.
6. **Maybe prescription** — clinician sends it → Pharmacy dispenses it.
   Dispensing takes the medicines out of stock and adds charges to the invoice.
7. **Invoice** — Billing opens the visit's invoice. It lists what was
   actually dispensed and charged. The patient (or their company) pays —
   in full or in parts.
8. **Visit closed** — when the clinician closes the visit (a signed note
   is needed), the visit stays forever on the patient's record under
   **Visits** in Patients.

**Example — Aisha's morning.** Aisha Namono, patient number `PT-000124-8`,
comes in with fever.

- Reception searches "Aisha". Found. Clicks **"Add walk-in to queue"**.
- Nurse Grace opens the visit from the Queue, records temperature 38.6,
  BP 120/80, pulse 96, weight 62 kg. A **Fever** warning appears.
- Dr Peter writes the SOAP note, adds diagnosis B54 Malaria
  (*type "malaria" in the diagnosis search*), orders a malaria test and a
  full blood count, and prescribes paracetamol and Coartem.
- The sample goes to the laboratory. Lucy records the sample, enters the
  results and verifies them. The malaria test is **Positive**.
- Brian in Pharmacy clicks **"Dispense remaining"**. Stock goes down,
  the invoice gets two new charges.
- Mary in Billing opens the invoice: consultation fee, two lab tests,
  two medicines. Aisha pays part with MTN MoMo now and the rest in cash
  next week. Receipt numbers `RCP-2026-…` are given for each payment.
- Dr Peter signs the note and closes the visit.

Every chapter in Part 2 shows your part of this story in detail.

## 1.6 Words you will see

| Word | Plain meaning |
|---|---|
| **Patient number** (`PT-000124-8`) | The patient's number for life. Never changes, never given to another person. Search accepts `PT-000124-8`, `000124-8`, or just `124`. |
| **Visit / encounter** (`VS-20261215-0007`) | One attendance at the clinic on one day. Numbers restart every day. |
| **Queue** | Today's waiting list, in arrival order. Statuses: **WAITING** → **CALLED** → **IN_PROGRESS** → **COMPLETED**. **CANCELLED** and **NO_SHOW** (patient did not come) end a queue entry without a visit. |
| **Appointment** | A booked future visit. Booking is not arriving: on the day, reception must **Check in** to put the patient in today's queue. |
| **Priority** | How urgent the queue entry is. Set by the clinic's practice, shown as a badge in the queue. |
| **Vitals / triage** | Temperature, blood pressure, pulse, breathing rate, oxygen (SpO₂), weight, height, glucose, pain score — recorded by the nurse before the clinician. Warnings like **High fever** or **Severe high BP** are information only; they never block your work. |
| **SOAP note** | The clinician's record of the visit: **S**ubjective (what the patient says), **O**bjective (what the clinician finds), **A**ssessment (impression), **P**lan (treatment). A note is first a **DRAFT** (can still be saved/changed by saving again), then **SIGNED** — a signed note can never be edited. |
| **ICD-10 diagnosis** | The standard code for a diagnosis, e.g. `B54` malaria. You can search by everyday word ("malaria", "sore throat") or by code. One diagnosis is **PRIMARY**, the rest are **SECONDARY**. |
| **Prescription** (`RX-20261215-0005`) | The clinician's medicine order for one visit. Statuses: **PENDING** (waiting in Pharmacy), **PARTIALLY_DISPENSED**, **DISPENSED**. |
| **Batch** | One delivery of a medicine, with its own expiry date and prices. Stock is taken from the batch that expires first (**FEFO** — first to expire, first out). The computer chooses; you never pick a batch yourself. |
| **Stock discrepancy words** | A medicine with **5 or fewer units** shows in orange and counts as low stock on Overview. Batches expiring within **30 days** also appear on Overview. |
| **Lab order** (`LAB-20261215-0005`) | A request for laboratory tests. Statuses: **ORDERED** → **IN_PROGRESS** → **COMPLETED** (or **CANCELLED**). |
| **Sample / accession number** (`SPC-20261215-0005`) | The specimen taken from the patient, recorded by the laboratory. It has a **condition**: ACCEPTABLE or REJECTED. |
| **Result statuses** | **PRELIMINARY** (entered, not yet checked) → **VERIFIED** (checked and released). A later correction is an **AMENDED** result — the old one is kept, never overwritten. Flags: **N** normal, **L/H** low/high, **LL/HH** critical low/high, **POS/NEG** positive/negative. |
| **Invoice** (`INV-2026-00128`) | The bill for one visit, built from actual services (dispensed medicines, verified lab tests, fees). Numbers restart every year. Statuses: **UNPAID**, **PARTIALLY_PAID**, **PAID**. Past its due date and not paid = **OVERDUE**. |
| **Receipt** (`RCP-2026-0107`) | The proof number for **one payment**. One receipt per payment, even part-payments. |
| **Discount** | A flat amount taken off an invoice, with an optional reason (e.g. "Staff family"). It replaces any previous discount. |
| **Balance due** | Invoice total minus payments so far. The computer works it out; it is never typed by hand. |
| **Company account** (`ACC-0001`) | A school/company/client that is billed later instead of the patient paying at once. Being "billed to a company" is **not** a payment — the company still owes the money by the due date (its payment terms). |
| **Statement** | The list of a company account's invoices in a date range, with billed/paid/balance totals. |
| **Staff member** | A person who works at the clinic (any job: nurse, cook, driver), kept in the **Staff** screen with job title and salary. A staff record is **not** a login. |
| **User / login** | An account for signing in to DrOryx, with a username, a role and a PIN or password. Managed in the **Users** screen by an Administrator. One login per person. |
| **PAYE / NSSF / take-home** | Payroll deductions. PAYE goes to URA. NSSF: staff pay 5%, the clinic pays 10% more. **Take-home** is what the staff member receives. |
| **Host / Client / Standalone** | The computer's setup (see 1.2). The host keeps the data; clients connect to it; Standalone works alone on one computer. |
| **Paired computer** | A client computer the host has accepted. Pairing is per computer, not per person. |
| **Disconnected** | A client computer has lost contact with the host. Wait for it to reconnect. You cannot save work while disconnected. |
| **Draft / Signed / Closed** | Draft = still being written. Signed = locked forever. Closed (visit) = finished; nothing more can be added. |

## 1.7 Numbers you will see

The computer gives every document a number. You never type these numbers
when creating records, and they are **never reused** — even a cancelled
document keeps its number.

| Document | Looks like | Restarts |
|---|---|---|
| Patient number | `PT-000124-8` | Never — one patient, one number, for life |
| Visit | `VS-20261215-0007` | Every day |
| Prescription | `RX-20261215-0005` | Every day |
| Lab order | `LAB-20261215-0005` | Every day |
| Sample (accession) | `SPC-20261215-0005` | Every day |
| Invoice | `INV-2026-00128` | Every year |
| Receipt | `RCP-2026-0107` | Every year |
| Company account | `ACC-0001` | Never |

Prices and charges on old documents never change afterwards. If a medicine
price changes today, yesterday's invoice still shows yesterday's price.

---

# Part 2 — Your guide by role

## Which screens can I see?

✓ = you can use it · — = hidden for your role (by design)

| Screen | Admin | Reception | Clinician | Nurse | Pharmacy | Billing | Laboratory | No access |
|---|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|
| Overview | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Patients | ✓ | ✓ | ✓ | — | ✓ | ✓ | ✓ | — |
| Queue | ✓ | ✓ | — | ✓ | — | — | — | — |
| Consultation | ✓ | — | ✓ | ✓ | — | — | — | — |
| Pharmacy | ✓ | — | — | — | ✓ | — | — | — |
| Laboratory | ✓ | — | ✓ | — | — | — | ✓ | — |
| Billing & Finance | ✓ | ✓ | — | — | — | ✓ | — | — |
| Accounts | ✓ | — | — | — | — | ✓ | — | — |
| Staff | ✓ | — | — | — | — | — | — | — |
| Payroll | ✓ | — | — | — | — | — | — | — |
| Users | ✓ | — | — | — | — | — | — | — |
| Network | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Settings | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |

Login kind: **Administrator** and **Billing** use a **password** (at least
8 characters). Every other role uses a **PIN** (4–8 digits).

## Chapter 4 — Administrator

You keep the clinic running: logins, staff, payroll, computers and backups.
You can use every screen. Because your actions affect everyone, check
before you click.

### 4.1 First setup — create the first Administrator

The very first time, no accounts exist. The login screen shows
**"Set up this clinic"**:

1. Type a **Username** (for example `owner`). Rules: 1–30 characters,
   only letters, digits and `_ - .` — no spaces.
2. Type a **Password** — at least 8 characters. Click **"Show"** to check it.
3. Click **"Create administrator"**. You are logged in at once.

This first Administrator is the way back in if everyone forgets a PIN.
Choose a strong password, and keep at least two Administrator accounts
(see 4.2) so the clinic is never locked out. Never write passwords on
paper stuck to the computer.

### 4.2 User management — logins, roles, PINs and passwords

This is how people get into DrOryx. A **User** is a login account.
Remember: a **Staff record** (Chapter 4.3) is the person and their job;
a **User** is only their way into the app. Most users are linked to a
staff member, so the login screen shows their real name. A user without
a staff link (for example external IT support) shows the username instead.

Only Administrators can open **Users**. Everyone else gets the message
*"User accounts can only be managed by an administrator."*

#### Create a new login

Do these steps in this order. **First add the person in Staff** (4.3),
then create their login here — that is 2 minutes of work and saves trouble.

1. Open **Users**. If nobody is selected, the form on the right says
   **"New user"**. (If a user is open, click **"+ New user"** first.)
2. **Staff member**: pick the person. The list shows *Name — Job title*.
   Leave it on **"No staff member (e.g. dev support)"** only for people
   who are not clinic staff.
3. **Username**: type the login name, for example `grace.nurse`.
   Rules: 1–30 characters; letters, digits and `_ - .` only; no spaces.
   Keep it simple and permanent — there is no "rename username" button.
4. **App role**: pick the role. A hint line under the picker explains what
   that role can do (see the role table below). Choosing the role also
   chooses the credential kind automatically:
   - Administrator, Billing → **Password** field (8+ characters)
   - Every other role → **PIN** field (4–8 digits)
5. Type a **temporary** PIN or password. This is not the person's real
   credential — they must change it at first login. Click **"Show"** to
   check what you typed before you hand it over.
6. Click **"Create user"**. A message confirms, for example
   *"Created user grace.nurse (Nurse)."*, and the new user opens on the right.
7. **Hand the temporary credential to the person privately** — in person,
   never through a patient record or a shared notebook. Tell them:
   "Log in with this, then the app will ask you to set your own."

**Worked example — Grace joins as a nurse.**

1. **Staff → New staff member**: Full name `Grace Mukasa`, Job title `Nurse`,
   Status `ACTIVE`, Start date today, Monthly gross salary `1200000`.
   Click **"Save staff"**.
2. **Users → New user**: Staff member `Grace Mukasa — Nurse`,
   Username `grace.nurse`, App role `Nurse`. The hint says
   *"Nursing station: queue and vitals in consultation. PIN login."*
   Type a temporary PIN, click **"Create user"**.
3. Grace opens DrOryx, clicks her name tile, types the temporary PIN.
   The app shows **"Set a new PIN"**: Temporary credential = the temp PIN,
   New PIN = her own PIN (4–8 digits). Click **"Save and continue"**.
   From now on only Grace knows her PIN.

#### Choosing the right role

Give the **smallest role that does the job**. Do not make everyone an
Administrator "just in case" — an Administrator can change logins, salaries
and payroll. Roles:

| Role | Can use | Login |
|---|---|---|
| **Administrator** | Everything, including Staff, Payroll, Users | Password |
| **Reception** | Patients, Queue, Billing (take payments) | PIN |
| **Clinician** | Patients, Consultation, Laboratory (orders) | PIN |
| **Nurse** | Queue, Consultation (vitals) | PIN |
| **Pharmacy** | Patients, Pharmacy | PIN |
| **Billing** | Patients, Billing & Finance, Accounts | Password |
| **Laboratory** | Patients, Laboratory | PIN |
| **No app access** | No work screens (Overview/Network/Settings only) — for payroll-only staff like a cook or driver. Login optional. | PIN |

#### Find and open a user

1. Click **Users**. The list shows Username, Staff, Role and Status.
   Use **"Filter username or name…"** to search (it also matches the
   staff name and role name).
2. Click the username or **"Open"**. The right pane shows the staff link,
   role (with its hint), login kind and status. If it says
   *"Must set their own credential at next login."*, the person has not
   changed their temporary credential yet — remind them.

#### Reset a forgotten PIN or password

1. **Users → Open** the person.
2. In **Reset PIN** (or **Reset password**), type a new **temporary**
   credential. Rules are the same: PIN 4–8 digits, password 8+ characters.
3. Click **"Reset credential"**.

What happens then (tell the person before they try to log in):

- Their **current sessions end now** — if they are logged in elsewhere,
  they will be logged out and must log in again.
- A locked login (too many wrong tries) is **unlocked at once**.
- At next login they see the **"Set a new PIN"** / **"Set a new password"** screen and must enter the
  temporary credential, then choose their own.
- Hand the temporary credential over **privately**, like a new login.

#### Deactivate and activate a user

Use this when someone leaves, is away long-term, or must not log in.

1. **Users → Open** the user → click **"Deactivate user"** (bottom right).
   The message confirms, e.g. *"grace.nurse deactivated."*
2. To allow them back, open the user again → **"Activate user"**.

Effects of deactivating:

- Login is **blocked immediately** and all their sessions end.
  Their name disappears from the login screen.
- The **record is kept** (status Inactive) — history is not deleted.
  There is no Delete button for users, by design.
- Two safety rules stop accidents:
  - *"you cannot deactivate your own account"* — you cannot lock yourself out.
  - *"this is the last active administrator"* — the clinic must always
    keep at least one active Administrator. Create a second Admin first
    if the first one is leaving.

> **Deactivating a user is not the same as removing a computer.**
> User access (who can log in) and computer pairing (which computers may
> connect) are separate. See 4.5 for revoking a computer.

#### User management rules and common messages

- **One login per staff member.** If you try to link a staff member who
  already has a login, you get *"this staff member already has a login"*.
  Open their existing login instead of creating a second one.
- **Usernames cannot repeat**: *"username is already taken"* — pick a
  slightly different name, e.g. `grace.m` or `grace.nurse2`.
- **There is no Edit button** for username, role or staff link after
  creation. Check the role and username carefully **before** clicking
  **"Create user"**. If a wrong login was created and the credential was
  not handed over yet, deactivate it and ask a senior Administrator or
  support for help creating the corrected login — do not improvise
  duplicate accounts.
- **Credential rules**: *"password must be at least 8 characters"* ·
  *"PIN must be 4 to 8 digits"*.
- **Username rules**: *"username must be 1–30 letters, digits, _ - ."*
- **Wrong credential**: *"invalid username or credential"* (the app never
  says which part was wrong), then a lock after 5 wrong tries (see 1.3).
- **Leaver checklist**: (1) **Users → Deactivate user**,
  (2) **Staff → set Status INACTIVE → Save staff** (4.3).
  Both steps are needed: deactivating the login stops app access;
  the staff status stops payroll. Reversing a leaver: activate the user
  and set staff Status back to ACTIVE.

#### Administrator good habits

- Keep **two active Administrator accounts** (different people).
- Give Billing its **password** role only to people who handle money.
- Review **Users** when staff join or leave — same day, not end of month.
- Never log in as another person, and never ask staff to tell you their PIN.
  If they forgot it, reset it (above) — you never need to know the old one.
- Temporary credentials are for **one handover only**. The owner changes
  them at first login; until then the login shows that warning.

### 4.3 Staff records

Open **Staff** (Administrator only). A staff record is the person:
full name, job title (free text — Surgeon, Cook, Driver…), phone,
status, start date and monthly gross salary in whole UGX.

1. **New staff member**: click **"+ New staff"** (top right of the form)
   to clear the form. Fill **Full name** and **Job title** (required),
   the rest is optional. **Salary** is optional — leave it empty only if
   the person is not on payroll yet; payroll will show "(no salary set)".
2. Click **"Save staff"**.
3. To edit someone, click **"Open"** on their row, change the fields,
   **"Save staff"** again. Filter by name/phone/job title or Status
   (All / Active / On leave / Inactive) to find people quickly.

Status matters:

- **ACTIVE** — working. Included in payroll.
- **ON_LEAVE** — away but still paid. Included in payroll.
- **INACTIVE** — left. **Never delete a staff record.** Set Status to
  INACTIVE and save; the record is kept for history, and payroll skips
  the person from then on.

Add the staff record **before** creating their login (4.2), so the login
can be linked to them and shows their real name on the login screen.

### 4.4 Payroll (monthly)

Open **Payroll** (Administrator only). Pay is calculated from each staff
member's monthly gross salary on their staff record.

1. Check **Staff** first: everyone who should be paid is ACTIVE or
   ON_LEAVE and has a salary. Fix mistakes there, not in Payroll.
2. In **Monthly payroll**, type the month as `YYYY-MM` (for example
   `2026-12`) and click **"Calculate"**. A preview shows, per person:
   Gross, PAYE, **NSSF 5%** (staff share), Take-home. People with no
   salary show *"(no salary set)"* and dashes — go back to Staff and
   fix the salary, then Calculate again.
3. Read the totals under the preview: *PAYE to remit to URA* ·
   *NSSF to remit (staff 5% + clinic 10%)* · *Take-home to staff*.
4. When the preview is correct, click **"Run payroll"**. This **locks**
   the month: a month can be run only **once**, and the payslips are
   frozen. Check twice before running — a salary change afterwards does
   not change a run that already happened.
5. Later, open any month under **Past runs → Open** to see its frozen
   payslips again (Name includes job title; NSSF staff and clinic
   shown separately).

> **Gotcha:** someone who joined or left mid-month is paid their full
> monthly salary in this simple payroll. There are no part-month amounts.
> Agree the clinic's practice with the Administrator before running payroll.

### 4.5 Network and pairing (computers)

Open **Network**. The top shows this computer's setup
(standalone / host / client) and, on the host, a banner
*"Sharing at \<IP\>:8899"* while sharing.

**Let a new computer connect (on the host computer):**

1. **Network → "Allow a new computer"**. A 6-digit code and its expiry
   time appear. Read the code to the person at the new computer
   **in the room** — codes expire in 2 minutes; make a new one if it lapses.
2. The new computer types the code and clicks **"Connect"** (steps in 1.2).
3. The computer now appears under **Paired computers**.

**Remove a computer:** in **Paired computers**, click **"Revoke"** next to
its name. It is disconnected at once and must pair again with a new code.
Message on that computer: *"Saved pairing was revoked. Pair again with a
new code."* Revoking a **computer** does not deactivate any **user login** —
do both if a computer is being retired *and* a person is leaving.

**If computers cannot find each other:** both computers must be on the
same clinic network (same Wi-Fi/LAN), the host must be on and sharing,
and the firewall must allow the app on **Private** networks. The Network
screen and first-run picker include a network check with a one-click fix
(one system password prompt) — use it, and choose **Private** if Windows
asks. If discovery still fails, type the host address from the host
screen by hand (**"Or enter the host address"**). Never turn the firewall
off completely.

**Change this computer's role:** use the buttons at the top of **Network**
(1.2). On the host, stopping sharing or closing the app asks for
confirmation — *"Other computers are connected to this one. Closing the
app will disconnect them."* Warn all stations before you confirm.

### 4.6 Settings, backup, export and import

**Settings** is open to everyone, but treat **Your data** as
Administrator work.

- **Appearance** (Light / Dark / Contrast) and **Display zoom**
  (Zoom out / Zoom in / Reset): personal to this computer, remembered
  between launches. Smaller zoom fits more on screen; larger is easier
  to read.
- **"Export patients (JSON)"** writes all patients to a file in the app's
  data folder (`exports/`). The message bar shows the path. Use it for
  backups or moving to a new host — never edit the file by hand.
- **"Import patients (JSON)"** reads `patients-import.json` from the
  `exports/` folder (put the exported file there first). Imported people
  are created as **new patients with fresh patient numbers** — so import
  the same file only once, or you will create duplicates.
- **"Back up database"** (host computer and standalone only) writes a safe
  copy of all clinic data into the `backups/` folder. Do this regularly
  (weekly is a good habit) and copy backups somewhere safe.
  - **To restore:** close DrOryx, keep a copy of the current `droryx.db`
    just in case, replace it with the backup file, then reopen.
  - **Warning:** restoring rolls the clinic back to the backup moment —
    records created after it are lost. Only an Administrator should
    restore, after warning all staff.

## Chapter 5 — Reception

Your screens: **Patients**, **Queue**, **Billing & Finance** (you can take
payments), plus Overview, Network, Settings.

### 5.1 Find a patient before you do anything

1. Open **Patients**. Type in **"Search name, number or phone…"** —
   search works as you type. Try the surname, the phone number, or part
   of the patient number (`124` finds `PT-000124-8`).
2. Click the name or **"Details"** to open the patient on the right.
   Check the ⚠ allergy line, blood group and chronic conditions.
3. **Always search first.** Registering the same person twice creates two
   patient numbers and splits their history. If you are not sure, ask the
   patient to spell the name, or check the phone number.

### 5.2 Register a new patient

If the person is truly new: click **"+ New Patient"** (bottom of the
sidebar) or clear the selection so the form on the right shows
**"Register patient"**.

1. Required: **First name**, **Last name**, **Sex** (F/M).
   Everything else can be filled later — but allergies and next-of-kin
   phone are worth asking now.
2. Helpful fields: **Date of birth**, **Phone**, **Blood group**
   (must look like `O+` — the form warns you if it is wrong),
   **Allergies** (tap the quick words below the field, or type freely,
   e.g. "Penicillin — rash"), **Chronic conditions**,
   **Company account (optional)** — set this if the patient's visits are
   normally billed to a company/school, **Address**, **Next of kin** +
   **Next of kin phone**.
3. Click **"Register patient"**. The message shows the new number,
   e.g. *"Registered Aisha Namono (PT-000124-8)."* Give the patient
   this number and tell them to bring it every visit.
4. Check the details on screen right away. There is no patient "Edit"
   button later — if something is wrong, tell the Administrator the same
   day instead of registering the person again.

### 5.3 Walk-ins and appointments

**Walk-in (patient is here now):** open the patient → **"Add walk-in to queue"**.
Message: *"Patient added to today's queue."* If the patient is
already queued today, the app says so and takes you to the Queue — do not
add them twice.

**Booked appointment (patient will come later):** open the patient →
**Book appointment** card: **Date**, **Time** (optional), **Reason**
(optional) → **"Book appointment"**. The appointment is saved; the patient
is **not** in today's queue yet.

**Appointment day — check in:** open **Queue**. The right pane lists
**Today's booked appointments**. Find the patient and click **"Check in"**.
They join today's queue. **"Cancel"** on that list cancels the booking.

### 5.4 The queue during the day

Open **Queue**. **Today's queue** shows Patient, Priority, Status, Time
and the next action:

- **"Call patient"** — select the patient (click their name), then
  **"Call patient"** in the right pane. Status becomes CALLED.
- **"Start"** (on the row) or **"Start visit"** (right pane) — opens the
  visit in Consultation and hands over to the nurse/clinician.
- **"Cancel"** — the patient will not be seen today; entry ends as CANCELLED.
- **"No-show"** — the patient did not come; entry ends as NO_SHOW.
  Use Cancel when the clinic cancels; No-show when the patient doesn't arrive.

Filter the queue with **"Filter name or number…"** when the list is long.

### 5.5 Payments at reception

You can take payments in **Billing & Finance** (Chapter 10) — many clinics
take the money at reception and leave company accounts to Billing.
Never promise a price from memory: open the invoice, read the charges,
then take the payment and give the receipt number from the message bar.

## Chapter 6 — Clinician

Your screens: **Patients**, **Consultation**, **Laboratory** (you order
tests, and you can also create a walk-in lab order), plus Overview,
Network, Settings.

### 6.1 Open a visit

You do not use the Queue screen yourself (it is hidden for Clinicians).
Reception or the nurse starts the visit, and it opens for you in
Consultation as IN_PROGRESS.

- If a visit was just started for you, Consultation opens it directly.
- From **Patients**: open the patient → **Visits** list → **"Open visit"**
  (useful to continue or review an older visit).

Consultation shows the patient on the left (number, sex, date of birth,
blood group, phone, **⚠ Allergies**, chronic conditions, recent visits)
and the work on the right. The chips at the top track progress:
*Triage done · Note signed · Labs ordered · Prescription sent · Visit closed*.

### 6.2 Write the SOAP note

In the **Clinical note (SOAP)** card:

- **S — Subjective**: what the patient says. Quick symptom words under
  **Quick symptoms** insert themselves when clicked; also type freely.
- **O — Objective**: your examination. **"Pull vitals"** copies the
  nurse's latest vitals into this box; **Quick exam findings** words can
  be tapped too.
- **A — Assessment**: your impression. **"Pull diagnoses"** copies the
  ICD-10 list below into this box.
- **P — Plan**: treatment and follow-up. If you already added prescription
  items, **"Pull Rx"** lists them here.

Click **"Save draft note"** to save without finishing:
*"Draft note saved. Sign it when ready."* You can save a draft, go and do
labs, come back, and save again.

When the note is correct, click **"Sign note"** on it.
**A signed note can never be edited.** If you made a mistake after signing,
tell the Administrator — do not create a duplicate visit to hide it.

### 6.3 Add diagnoses (ICD-10)

In **Diagnoses (ICD-10)**:

1. **"Search diagnosis (type everyday term or code)"** — type `malaria`,
   `high bp`, `sugar`, `tooth pain`, `uti`… and click the match to fill the code
   and description automatically. The built-in catalogue covers ~700
   diagnoses across 18 categories (heart, respiratory incl. URTI/LRTI/COPD,
   skin incl. fungal, diabetes, STI, stomach/gut, psychiatric, dental,
   HIV/TB/malaria, maternal, eye/ENT, nerves, joints, blood, children,
   injuries, symptoms and selected cancers). Use the **Category** list to
   narrow the search first if you like.
2. **You do not need to know the code.** Type the **Description** yourself
   and leave **ICD-10 code (optional)** blank — the diagnosis is saved by
   description alone and shows as "(no ICD-10 code)". Editing a picked
   catalogue match clears the link, so what you typed is what is saved.
3. Tick **Save to diagnosis catalogue for future use** (clinicians and
   administrators) to also add your typed diagnosis to the catalogue for
   everyone — pick a **Category** first. Next time it appears in search,
   marked "custom".
4. Tick **Primary diagnosis** for the main diagnosis; leave others secondary.
5. Click **"Add diagnosis"**. The list shows PRIMARY/SECONDARY badges.

Add diagnoses **before** signing the note if possible, so
**"Pull diagnoses"** works in the Assessment.

### 6.4 Order laboratory tests (from the visit)

In the **Laboratory** card of Consultation:

1. Type a **Reason (optional)**, e.g. "Fever, ?malaria".
2. Search and tick the tests (search by name, nickname or category —
   "blood slide", "sugar"…). Tick **STAT** only if it is needed now.
3. Click **"Send order to Laboratory"**. The order (`LAB-…`) appears in
   the Laboratory worklist and here under your visit.

Results come back to this same card when the laboratory verifies them.
Prices of verified tests are charged to the visit's invoice automatically.

### 6.5 Prescribe

In **Prescriptions**:

1. **"Search medicine"** — type name, code or generic. Click a match to
   select it (the **Medicine** field shows your choice).
2. Fill **Dose** (e.g. `500mg`), **Route** (e.g. `PO`), **Quantity**
   (whole units only), **Frequency** (e.g. `BD`), **Duration** (e.g.
   `5 days`) and optional **Instructions** (e.g. "Take after food").
3. Click **"Add item"** for each medicine. **"Remove"** deletes a wrong line.
4. Click **"Send prescription to pharmacy"**. The prescription (`RX-…`,
   status PENDING) appears in Pharmacy at once.

If a medicine is not in the list, it is not in the pharmacy catalogue yet —
ask Pharmacy to add it (Chapter 8). Do not invent a substitute name.

After sending, **"Pull Rx"** can copy the items into your note's Plan.

### 6.6 Close the visit

Click **"Close visit"** at the bottom of Consultation when the patient
is done. **Closing requires a signed note.** Chips show Visit closed ✓,
and the visit can no longer be changed — it stays on the patient's
record under **Visits**. Closing a visit does **not** take payment:
Billing still needs the patient to pay the invoice.

## Chapter 7 — Nurse

Your screens: **Queue**, **Consultation** (vitals/triage), plus Overview,
Network, Settings.

### 7.1 Take the patient from the queue

1. Open **Queue**. The row shows **"Start"** while WAITING/CALLED and
   **"Open"** while IN_PROGRESS. Clicking either opens the visit in
   Consultation.
2. Check the patient card on the left: identity, **⚠ Allergies**,
   chronic conditions, recent visits.

### 7.2 Record vitals / triage

In **Vitals / triage** (in Consultation):

1. Type what you measured. Fill what you have — blank fields are fine:
   **Temperature** (°C), **Pulse**, **SpO₂** (%), **BP systolic** and
   **BP diastolic** (mmHg), **Resp rate**, **Weight** (kg), **Height** (cm),
   **Glucose** (mmol/L), **Pain score** (0–10).
2. **"Repeat last recorded"** copies the patient's previous vitals into
   the form — edit the values, then record. BMI is worked out for you
   when weight and height are present.
3. Click **"Record vitals"**. *"Vitals recorded."* confirms it.

The latest vitals are shown at the top with warnings when values are
abnormal, for example **Fever / High fever**, **Elevated BP / Severe high
BP**, **Low SpO₂**, **Critical pulse**, **Low/High glucose**. These
warnings are information to help you — they never block your work.
Tell the clinician at once about severe warnings (High fever, Severe
high BP, Critical pulse, Critical SpO₂, Low glucose).

Checks the app enforces (fix the value, don't force it):

- BP systolic must be **greater than or equal to** diastolic.
- Pain score between **0 and 10**.
- Temperature, SpO₂, weight, height and glucose must be in realistic
  ranges — if the app says a value is "out of range", you probably typed
  an extra digit. Re-measure or re-check your typing.

Queue buttons move the patient forward (WAITING → CALLED → Start visit).
If the patient is not physically with you yet, use **"Call patient"**
first and **"Start visit"** when they are with you.

## Chapter 8 — Pharmacy

Your screens: **Patients**, **Pharmacy**, plus Overview, Network, Settings.

### 8.1 Dispense a prescription

Open **Pharmacy**. The right pane, **Prescriptions to dispense**, lists
every PENDING or PARTIALLY_DISPENSED prescription automatically —
including the patient, the `RX-…` number, and for each item: dose, route,
frequency, duration, prescribed quantity and dispensed-so-far.

1. Check the items against the prescription on screen.
2. Click **"Dispense remaining"**. Stock is taken automatically from the
   batch that expires first (FEFO), and the charges go to the visit's
   invoice at the batch's selling price. Message: *"Prescription dispensed.
   Stock updated."*
3. If stock is short, the message says how many are short, e.g.
   *"insufficient stock for Paracetamol: 4 short"* — nothing is deducted.
   Tell the clinician, and receive stock (8.3) when it arrives, then
   dispense again. Partial dispensing is normal: the prescription stays
   PARTIALLY_DISPENSED until the remainder is given.

Reliable habits:

- **Never pick a batch yourself** — FEFO is automatic.
- Clicking dispense twice will not deduct twice. If you see
  *"Dispense failed"*, read the reason before retrying.
- A prescription only appears here after the clinician clicks
  **"Send prescription to pharmacy"**. If a patient says "the doctor sent
  my medicine" but nothing shows, ask the clinician to check Consultation.

### 8.2 Watch the stock

The left pane (**Stock** tab) lists code, medicine, units remaining and
nearest expiry. Filter with **"Filter code or name…"**.

- **Orange numbers (5 or fewer units)** = low stock. Reorder before it
  reaches zero.
- Overview's **Needs attention** also counts low-stock medicines and
  batches expiring within 30 days. Check Overview each morning.

### 8.3 Add a medicine and receive stock

**Add medicine** tab (only when the medicine is new):

1. Use **"Search common medicines"** first (type a name, brand or class,
   e.g. `panadol`, `coartem`) — it may already exist. A duplicate code
   gives *"A medicine with this code is already in the catalogue."*
2. Fill **Code** (e.g. `PCM500` — keep codes short and consistent),
   **Name** (e.g. Paracetamol), **Generic name**, **Strength**,
   **Form** and **Unit** as applicable, then click **"Add medicine"**.

**Receive stock** tab (when a delivery arrives):

1. Pick the **Medicine** (search by name, code or generic).
2. Fill **Batch number**, **Quantity** (whole units), **Expiry date**,
   **Purchase price (UGX)** and **Selling price (UGX)** — selling price
   is what patients are charged on the invoice.
3. Click **"Receive stock"**. *"Stock received."* confirms it, and the
   Stock table updates. Check the expiry date twice — a wrong expiry
   date puts the batch in the wrong FEFO order.

## Chapter 9 — Laboratory

Your screens: **Patients**, **Laboratory**, plus Overview, Network,
Settings. You also receive orders from Consultation.

### 9.1 The worklist

Open **Laboratory → Worklist**. Tabs: **Worklist**, **New order**,
**Test catalogue**, **Patient results**.

Pending orders show the patient, order number (`LAB-…`), status and each
test with its specimen and tube type. Filter by patient, order number or
test name. Click **"Open"** to work on an order.

### 9.2 Record the sample (accessioning)

In the order detail, under **Samples**:

1. **Specimen** defaults from the order — change only if you took a
   different specimen. Pick the **Tube** (EDTA purple top, Plain red top,
   Fluoride grey top, Citrate blue top, or Other) and **Condition**
   (ACCEPTABLE / REJECTED).
2. Click **"Record sample"**. The sample gets its accession number
   (`SPC-…`); write it on the tube label if your clinic labels samples.

If the sample is **REJECTED** (clotted, wrong tube, too little…), record
it as rejected, request a repeat sample, and note it in the report
comment when you verify (9.4 offers the phrase
*"Sample rejected — repeat sample requested."*). Do not enter results
from a rejected sample.

### 9.3 Enter results

Under **Results**, each test (panel components are listed one by one)
shows its unit and normal range. Type the value in the way the test asks:

- **A number** — type the value. The flag is worked out for you.
- **A choice** — tap one of the choices (e.g. Negative/Positive).
- **Written report** — type the text; quick-comment phrases for that
  test may appear as tappable words.

Click **"Save result"** for that test. The result is **PRELIMINARY**
until verification. Saving again before verification simply updates it.

### 9.4 Verify and release

1. When all results for the order are entered, add an optional
   **Report comment** (tappable phrases insert themselves — tap once to
   add, tap again to remove; nothing is added for you automatically).
2. **Critical results (HH/LL flags):** a warning appears. You **must**
   fill **Critical result notified to** — the name of the clinician you
   phoned and read the result back to. Verification is blocked until
   you do. A quick phrase *"Critical value phoned and read back."* is
   offered.
3. Click **"Verify & release"**. The order becomes COMPLETED, results
   are VERIFIED, and (for visit-linked orders) the test charges go to
   the visit's invoice.

### 9.5 Correcting a verified result (amendment)

Verified results cannot be edited directly. Click **"Amend result"** on
the verified result:

1. Type the **Amended value** and a **Reason for amendment** (required —
   tappable reason phrases help). Be honest and specific:
   "Transcription error, 7.2 not 2.7", "Repeat run confirmed".
2. Click **"Save amendment"**. A **new** result row replaces the old one;
   the original is kept as superseded history. Message: *"Result amended.
   The original is kept as superseded."*

### 9.6 Patient results and trends

**Patient results** tab: search the patient, and you see their verified
results with plain-words explanations and a **Trend** view over time.
Use it when a clinician or patient asks "how was the sugar last visit?" —
you do not need to flip through paper files.

### 9.7 New orders and the test catalogue

**New order** tab is for walk-in lab patients who have no open visit:
search the **Patient** by name or patient number, tick tests (search by
name, nickname or category — "blood slide", "sugar"…), add an optional
**Reason**, tick **STAT** only if urgent now, then
**"Send order to Laboratory"**. It lands in the Worklist like any order.

**Test catalogue** tab is the clinic's test list (name, nickname, specimen,
tube, price, unit, normal range, result type). Clicking a test lets you
edit its price, values or ranges — **changes apply to future orders only**;
old orders and reports keep the values they were created with.
**"Create your own test"** adds a new test (only the test name is
required; codes like LOINC are optional, under **Advanced**).
Set the **Price (UGX)** carefully: it becomes the invoice charge.
If two tests seem to be the same, prefer the existing one — the form
warns *"A test with this name already exists"*.

## Chapter 10 — Billing

Your screens: **Patients**, **Billing & Finance**, **Accounts**, plus
Overview, Network, Settings. Reception can also take payments, but
company accounts and statements are yours.

### 10.1 Find and open an invoice

Open **Billing & Finance**. Filter invoices by number or patient name,
and by status tabs: **All / Unpaid / Partial / Paid / Overdue**.
Click **"Open"** (or the invoice number).

From a visit: if a visit is selected, the button
**"Open invoice for current visit"** creates/opens that visit's invoice.
Invoices are built from **actual services** — dispensed pharmacy items
and verified lab tests appear automatically, at the prices they had when
they were given. A new visit with nothing dispensed or charged yet shows
*"No charges yet"* — that is normal, not an error.

The invoice detail shows: Subtotal, Discount, **Total**, Paid so far,
**Balance due**, Status (and OVERDUE if past the due date), due date,
who it is billed to, every charge line (`quantity × unit price = total`)
and every payment with its receipt (`RCP-…`) number.

### 10.2 Record a payment

1. Open the invoice. Check **Balance due** and the charges with the patient.
2. In **Record payment**: type **Amount (UGX)** in whole shillings,
   pick **Method** — CASH, MTN_MOMO, AIRTEL_MONEY, BANK or CARD —
   and add the **Reference** if there is one (e.g. MoMo transaction id).
   **"Fill remaining balance"** copies the balance into the amount for you.
3. Click **"Record payment"**. Message: *"Payment recorded — receipt
   RCP-2026-…"*. Give the patient that receipt number.
4. **Part payment is fine.** Pay part now, record the rest later; the
   status becomes PARTIALLY_PAID and the balance drops.
5. **Split tender is fine too.** Example: UGX 30,000 total — record
   `20000` by MTN_MOMO, then record `10000` by CASH. Two payments, two
   receipts, balance zero.
6. Double-check amount and method **before** you click: there is no
   "undo payment" button. Pressing the same payment twice will not
   double-record it, but a wrong amount needs the Administrator/Billing
   lead to sort out with the patient — never quietly edit old records.

### 10.3 Discounts

In **Discount** (only while the invoice is not PAID): type a flat
**Discount (UGX)** and an optional **Reason** (e.g. "Staff family",
"Goodwill"), then **"Apply discount"**. The new amount **replaces** the
old discount. Rules the app enforces:

- Discount cannot be negative or bigger than the subtotal.
- The discounted total cannot drop below what is already paid
  (a discount *can* complete a part-payment — e.g. total 50,000,
  paid 45,000, discount 5,000 → PAID).

### 10.4 Bill a company, and due dates

In **Bill to company / due date**:

- Pick a company in **Bill to** and click **"Set company"**.
  The invoice now belongs to that company's account and its **due date
  is set from the company's payment terms automatically**
  (month-end, Net 15, Net 30, or custom days). Being billed to a company
  is **not** a payment — the amount is still owed until the company pays.
  A patient's default company (set at registration or by Billing) is
  applied to their visits by default, but you can change it per invoice.
- Or set **Due date (promised by)** yourself with **"Set due date"**
  for a patient paying later. Clear it by emptying the field and saving.
- Invoices past their due date and still unpaid show in the **Overdue**
  filter and on Overview's outstanding balance.

### 10.5 Company accounts and lump-sum payments

Open **Accounts** (Billing and Administrator only).

**Create or edit a company:** the form on the right (**Company account**):
**Name** (required), **Type** (COMPANY / INDIVIDUAL / NGO / SCHOOL),
**Contact** person and **Phone** (optional), **Payment terms**
(MONTH_END, NET_15, NET_30, CUSTOM_DAYS + **Custom days** number),
**Status** (Active/Inactive) and **Notes**. Click **"Save account"**;
the message shows its account number (`ACC-…`). Click **"New account"**
to clear the form for the next company. Inactive companies cannot receive
payments until reactivated — their history is kept.

**Read an account:** click it in the list. You see terms, contact,
*Total billed*, *Total paid*, **Balance owed**, unallocated credit, and
open/overdue counts. The list also shows each company's balance owed
and overdue count, so chasing overdue companies starts here.

**Record a company payment (lump sum):** in **Record company payment**,
type **Amount received (UGX)**, pick the **Method**, add a **Reference**
(e.g. bank transfer ref) and click **"Record payment"**. The money pays
the **oldest open invoices first**; anything extra stays as account
credit and is used automatically on later invoices. The message tells
you the receipt number, how many invoices were settled and the credit left.

**Statements:** in **Statement**, pick **From** / **To** dates and click
**"Show statement"**. Each invoice line shows Total · Paid · Balance,
with a billed/paid/balance summary at the bottom — use this when a
company asks "what do we owe?".

## Chapter 11 — No app access

Some staff are on the clinic payroll but never use DrOryx (cook, driver,
gardener). Their role is **No app access**: they can be added as
**Staff** (so payroll includes them) and may have a login that sees only
Overview, Network and Settings — or no login at all. That is normal.
If such a person needs to use the app later, an Administrator changes
their path by creating a proper login with a working role (Chapter 4.2).

---

## Chapter 12 — Practice exercises for training

Use these with a trainer watching. Button names are exact. Work through
the whole patient story once together, then let each trainee do their
own part. (Practise on a training copy/demo data — see the note at the top.)

1. **Reception:** Find Aisha (`PT-000124-8`). Add her as a walk-in.
   Book an appointment for her next week. Check her in today
   (trainer cancels it afterwards in practice data).
2. **Nurse:** Start Aisha's visit. Record vitals with a fever
   (temp 38.6). Change BP systolic to a value **below** diastolic and
   see the error; fix it. Then use **"Repeat last recorded"**.
3. **Clinician:** Write a SOAP note using **"Pull vitals"**. Add diagnosis
   by typing `malaria`. Save a draft, then edit and sign it.
   Order a malaria test (STAT off) and prescribe paracetamol 500mg PO BD
   3 days ×6. Send it to Pharmacy. Try **"Close visit"** — it works only
   because the note is signed.
4. **Laboratory:** Open the order. Record a RED-top sample as ACCEPTABLE.
   Enter a **Positive** result, verify and release it. Then try verifying
   a critical result (HH) **without** a notified-to name — see the block —
   then fill it and verify. Amend a verified result with a reason.
5. **Pharmacy:** Dispense Aisha's prescription. Receive a new batch of
   paracetamol with a near expiry date and confirm Stock order changes.
6. **Billing:** Open Aisha's invoice. Check the charges match the pharmacy
   and lab work. Pay part by MTN MoMo with a reference, then finish in cash
   (split tender). Apply a small discount with a reason on a second
   practice invoice and watch the total change.
7. **Administrator:** Add a fake staff member with a salary.
   Create their login (Nurse role, temporary PIN). Log out, log in as
   them, set their own PIN. As Administrator, reset their PIN.
   Run a payroll Calculate for this month and read the totals —
   the trainer decides whether to actually Run it.
8. **Everyone:** Log in with a wrong PIN 5 times and see the lock message.
   Disconnect the host (trainer) and watch clients show Disconnected.

**Trainer sign-off:** trainee can do their chapter's daily tasks without
help, knows where the messages appear, and knows Chapters 1.6–1.7 words
and numbers. Initial and date per role here:

| Role | Name | Trainer initials | Date |
|---|---|---|---|
| Reception | | | |
| Nurse | | | |
| Clinician | | | |
| Pharmacy | | | |
| Laboratory | | | |
| Billing | | | |
| Administrator | | | |

---

# Part 3 — Daily checklists, gotchas and problems

## Morning opening (5 minutes)

1. Host computer is on, logged in, and shows the
   *"Sharing at \<IP\>:8899"* banner. Client computers are on the same
   network.
2. Log in with **your own** login on your computer.
3. Open **Overview**. Read **Today's flow**, **Up next**,
   **Needs attention** (waiting patients, pending prescriptions/lab
   orders, unpaid invoices, expiring batches, low stock).
4. Check **Queue**: today's appointments to expect, patients already waiting.

## During the day

- Work only in your screens; hand over by using the app buttons
  (**Start visit**, **Send prescription to pharmacy**,
  **Send order to Laboratory**, **Dispense remaining**,
  **Verify & release**) — the next station sees the work at once.
- Read the message bar after every action.
- If a patient is not yours to help (screen hidden), walk them — or the
  record — to the right station instead of sharing your login.

## End of day

- **Reception:** tomorrow's appointments booked; today's queue has no
  one left WAITING who actually came (Cancel/No-show as needed).
- **Clinician:** visits closed with signed notes.
- **Laboratory:** no ORDERED orders left unverified without a reason.
- **Pharmacy:** pending prescriptions dispensed or followed up;
  expiring/low stock noted for ordering.
- **Billing:** today's payments recorded; overdue list checked.
- **Administrator (host):** run **Settings → "Back up database"**
  regularly (weekly at least). Export patients (JSON) when moving data.

## Monthly office jobs

- **Billing:** statements for companies with balances; chase Overdue.
- **Administrator:** Payroll — Calculate, check, Run (Chapter 4.4).
  Review **Users** and **Staff** for joiners/leavers.

## Gotchas — read this before you get stuck

| What you see | Why | What to do |
|---|---|---|
| A screen is missing from my sidebar | Your login role cannot use it (see Part 2 table) | Work in your screens; ask the right role/station to help. Never share logins. |
| "Disconnected" / "Not connected" | Host is off, on another network, or unreachable | Check host is on and sharing; same Wi-Fi/LAN; firewall Private (Network check). Saved clients reconnect by themselves. |
| Host not found in the list | Discovery needs both computers on the same private LAN | Click **"Search again"**, or type the host address by hand → **"Use this address"**. |
| "Pairing failed" / code expired | Codes die after 2 minutes | On the host: **"Allow a new computer"** again; type the new code quickly. |
| "Saved pairing was revoked" | An Administrator revoked this computer | Pair again with a fresh code from the host. |
| "This host runs an incompatible version" | Host and client app versions differ | Update **both** computers to the same version. |
| I registered the same patient twice | Search was skipped | Stop. Tell the Administrator the same day with both numbers. Always search before registering. |
| Patient "already in today's queue" | Today's entry already exists | Use the existing queue entry. Never add twice. |
| Booked patient not in queue | Booking ≠ arriving | On the day, **Queue → Check in** the appointment. |
| "Close visit" fails | No signed note yet | Clinician: finish the note, **"Sign note"**, then close. |
| Signed note has a mistake | Signed notes are locked forever | Tell the Administrator. Do not make a fake new visit. |
| Prescription missing in Pharmacy | Not sent, or medicine not in catalogue yet | Clinician clicks **"Send prescription to pharmacy"**; Pharmacy adds missing medicines (8.3). |
| "insufficient stock … short" | Not enough units in any batch | Nothing was deducted. Receive stock, then dispense again; tell the clinician. |
| Invoice shows no charges | Nothing dispensed/verified yet | Charges appear when Pharmacy dispenses and Laboratory verifies (visit-linked). |
| Charge price looks old | Prices are snapshots | Old invoices always show the price at the time. This is correct. |
| Discount will not save | Bigger than subtotal, or total would drop below amount paid | Lower the discount to a valid amount (10.3). |
| Lab "Verify & release" blocked | Critical result (HH/LL) has no notified-to name | Phone the clinician, read back, type their name, then verify. |
| Rejected sample | Condition was REJECTED at accessioning | Request a repeat sample; note it in the report comment (9.2). |
| No **Print** button for receipts/notes | This version keeps records on screen | Read/give the receipt number from the message bar. Do not look for printing in this version. |
| Wrong payment amount entered | Payments cannot be undone in the app | Stop and involve Billing lead/Administrator with the patient present; never edit history quietly. |
| Login locked | 5 wrong tries ≈ 15 minutes lock | Wait, or ask an Administrator to reset the credential (unlocks at once). |
| "session expired … log in again" | Session ended (24 h, reset, or deactivation) | Log in again. If it repeats, ask the Administrator. |
| User missing from login screen | Deactivated, or never created | Administrator: check **Users** status; activate or create (4.2). |
| "username is already taken" / "staff member already has a login" | One login per person/username | Open the existing login instead of creating a duplicate (4.2). |
| Payroll shows "(no salary set)" | Staff record has no salary | Administrator: add salary in **Staff**, then Calculate again. |
| Payroll month won't run twice | A month runs once and locks | Open the existing run under **Past runs**; fix salaries next month. |
| Import created new patient numbers | Import always creates fresh patients | Import each file once only. Search before importing again. |
| Backup button missing on my computer | Backup exists only on host/standalone | Use the host computer for **"Back up database"**; export still works via connection. |
| Text too small / screen too dark | Display settings are per computer | **Settings → Appearance / Display zoom**. |

## The golden rules

1. Search before you register. One patient, one number, for life.
2. Use your own login. Never share PINs, passwords or pairing codes.
3. Read the message bar after every click.
4. Let the computer choose batches (FEFO), flags, balances and references
   — check them, don't fight them.
5. Signed is signed. Verified is corrected by amendment. Paid is history.
   If you made a mistake, involve the Administrator the same day.
6. One host per clinic. Host off = clients wait (Disconnected).

---

# Appendix A — Cheat sheets

## A.1 Numbers

`PT-` patient (never resets) · `VS-` visit (daily) · `RX-` prescription
(daily) · `LAB-` lab order (daily) · `SPC-` sample (daily) · `INV-` invoice
(yearly) · `RCP-` receipt, one per payment (yearly) · `ACC-` company
account (never resets).

## A.2 Statuses

- **Queue:** WAITING → CALLED → IN_PROGRESS → COMPLETED / CANCELLED / NO_SHOW
- **Appointment:** BOOKED → CHECKED_IN (→ COMPLETED on visit / CANCELLED)
- **Visit:** IN_PROGRESS → CLOSED
- **Note:** DRAFT → SIGNED (locked)
- **Prescription:** PENDING → PARTIALLY_DISPENSED → DISPENSED
- **Lab order:** ORDERED → IN_PROGRESS → COMPLETED / CANCELLED
- **Lab result:** PRELIMINARY → VERIFIED (corrections are AMENDED rows)
- **Invoice:** UNPAID → PARTIALLY_PAID → PAID (+ OVERDUE flag by due date)

## A.3 Money quick rules

- Whole UGX only: type `5000`, not `5,000`.
- Part-payments and split tender (Cash + MoMo) are normal: one
  **Record payment** per amount/method; one receipt (`RCP-…`) each.
- "Billed to company" ≠ paid. Due dates follow the company's terms.
- Lump-sum company payments pay oldest invoices first; extra stays as credit.

## A.4 Who do I ask?

| Problem | Ask |
|---|---|
| Forgotten PIN/password, locked login, wrong role | Administrator |
| New starter / leaver logins | Administrator (Users + Staff) |
| Host off, pairing, "Disconnected", version mismatch | Administrator (Network) |
| Medicine missing from catalogue, low stock | Pharmacy |
| Test missing or wrong price/range | Laboratory (Test catalogue) |
| Invoice charge dispute, company balance | Billing |
| Wrong patient details, duplicate patient | Administrator — same day |
| Backup / restore / import-export | Administrator (host computer) |

# Appendix B — Messages you may see

| Message | Meaning / action |
|---|---|
| *"Patient added to today's queue."* | Success. Continue. |
| *"Already in today's queue — …"* | Don't add again; go to Queue. |
| *"Registered \<name\> (\<PT-…\>)."* | New patient created. Note the number. |
| *"Visit \<VS-…\> started."* | You're in Consultation for that visit. |
| *"Vitals recorded."* / *"Draft note saved…"* / *"Note signed."* | Saved/signed exactly as named. |
| *"Prescription dispensed. Stock updated."* | Done; invoice charged. |
| *"insufficient stock for \<medicine\>: N short"* | Nothing deducted. Receive stock / tell clinician. |
| *"Laboratory results verified and released."* | Order complete; charges posted. |
| *"Result amended. The original is kept as superseded."* | Normal correction path. |
| *"Payment recorded — receipt RCP-…"* | Give patient that receipt number. |
| *"Discount saved — total … UGX."* | New discount is live on the invoice. |
| *"Invoice billed to the company account / patient."* | Who owes has changed; not a payment. |
| *"Recorded RCP-… — N invoice(s) settled, X UGX credit left."* | Company lump sum applied oldest-first. |
| *"Created user \<name\> (\<role\>)."* | Login made; hand over the temporary credential privately. |
| *"Credential reset for \<name\>. They must change it at next login."* | Sessions ended; temp credential must be handed over privately. |
| *"\<name\> deactivated / activated."* | Login blocked / allowed again. Staff status is separate. |
| *"invalid username or credential"* | Wrong name or PIN/password (not told which). Slow down; after 5 tries, locked ~15 min. |
| *"session expired or invalid — please log in again"* | Log in again. |
| *"account locked …"* | Wait ~15 min or Administrator reset. |
| *"you cannot deactivate your own account"* / *"this is the last active administrator"* | Safety guards. Create a second Admin first. |
| *"username is already taken"* / *"this staff member already has a login"* | Open the existing login; don't duplicate. |
| *"Pairing failed: …"* / *"Find or enter a host address first."* | Fresh code from host; select/type host first. |
| *"This host runs an incompatible version. Update both computers."* | Update host **and** clients. |
| *"Could not reach host at …"* | Host off/wrong network/address. Check Network. |
| *"Exported patients to …"* / *"Imported N patients (M failed)."* / *"Database backed up to …"* | File actions done; path in message. Import always creates new numbers. |
| *"Amount must be a whole number of shillings."* | Remove commas/decimals from money fields. |
| *"Quantity must be a whole number."* / *"Choose a medicine first."* | Fix the form fields named. |

---

*DrOryx User Guide — keep this copy with the training materials and update
it when screens or buttons change. Button names above match the current app.*
