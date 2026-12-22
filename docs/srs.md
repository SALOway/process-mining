# Software requirements specification

- Product: Stezhka, first release.
- Status: draft, 2026-11-30. All sections are written; the items still to be 
  determined are listed in appendix 5.4.
- Conforms to ISO/IEC/IEEE 29148:2018, which supersedes IEEE 830-1993.

## 1. Introduction

### 1.1 Purpose

Stezhka is a process mining system. It imports event logs and process models from 
files that users upload and keeps these files, discovers process models from event 
logs, checks how event logs conform to process models, enhances process models with 
information from event logs, and computes statistics of event logs. Process mining 
experts compose these analysis steps into workflows and publish them as templates; 
business analysts without process mining knowledge run the templates and use the 
results to make decisions.

### 1.2 Scope

This specification covers the first release of Stezhka.

The first release imports event logs from XES and CSV files, and process models 
from PNML files, that users upload into file storages of their own. It offers one 
analysis technique each for process discovery, conformance checking and 
enhancement, together with basic statistics, process graphs of process models and 
the export of results. Users build workflows from these analysis steps and groups 
of them in a web browser, publish them as templates, which others run or use as 
steps, and run workflows and templates; the system keeps the results and a history 
of runs that records the configuration of each run, so that runs can be repeated. 
Other systems use the same capabilities through an API. The first release consists 
of a platform, which keeps files, workflows, templates, runs and results, and of 
modules, which provide the analysis steps (1.3.2).

The first release serves the goals G-1 and G-2 of the vision [VIS]: business 
analysts obtain results by running templates that experts prepared, and experts 
capture their work as templates instead of repeating it. It prepares G-3, extension 
by third parties, which belongs to a later release.

The first release does not import event data from databases, restrict a run to part 
of an event log, edit process models, present process models in BPMN, monitor 
running cases, predict, simulate or recommend, use generative AI, execute actions 
in source systems, mine tasks, or prepare event logs from raw data.

This specification agrees with the vision [VIS] and refers to its items by their 
identifiers (1.4).

### 1.3 Product overview

#### 1.3.1 Product perspective

Stezhka is a self-contained system; it is not part of a larger system. Users reach 
it through a web browser, and other systems through its API; both communicate with 
it over HTTP. Event logs, as XES or CSV files, and process models, as PNML files, 
reach the system through either channel, and exported results leave it the same 
way. The system keeps its own data on the storage of the computer it is installed 
on.

```text
  U-1, U-2 in a web browser            other systems
  (web interface with previews)
             │                               │
             │ HTTP                          │ HTTP (API)
             │  in:  XES, CSV, PNML files    │  in:  XES, CSV, PNML files
             │  out: results, exported files │  out: results, exported files
             ▼                               ▼
  ┌────────────────────────────────────────────────────┐
  │                      Stezhka                       │
  │   platform: file storages, workflows, templates,   │
  │             runs, results, history of runs         │
  │   modules:  XES, CSV, PNML, alpha algorithm,       │
  │             token replay, statistics,              │
  │             process graphs of Petri nets           │
  └────────────────────────────────────────────────────┘
       runs on Linux; keeps its data on local storage
```

The system operates within the following conditions:

- **System interfaces.** None besides those listed below.
- **User interfaces.** Users work with the system through a web browser.
- **Hardware interfaces.** The system uses no hardware beyond that of the computer 
  it runs on.
- **Software interfaces.** The system runs on Linux. It accepts event logs as XES 
  files [XES] and CSV files [CSV] and process models as PNML files [PNML], and 
  delivers exported results as files, through its user interface and its API.
- **Communications interfaces.** Web browsers and other systems communicate with 
  the system over HTTP [HTTP].
- **Memory.** The amount of primary and secondary memory the system needs depends 
  on the size of the event logs; section 3.2 states the targets.
- **Operations.** The system is installed in one of two modes: on one person's own 
  computer, for that person alone, or on a server shared by a team. Users start 
  runs; once started, a run proceeds without user interaction until it completes, 
  fails or is cancelled. Operators back up and restore the data the system keeps.
- **Site adaptation.** At installation, the operator chooses the mode, the network 
  address at which the system is reached, the location of the data the system 
  keeps, and the retention period of removed files (3.1.1).
- **Interfaces with services.** None; the first release uses no external services.

#### 1.3.2 Product functions

The first release consists of the platform and eight modules. The functions of the 
platform:

- **File storage.** Upload files into a file storage of one's own, remove them and 
  restore recently removed files (CAP-3).
- **Workflows, groups and templates.** Build workflows from analysis steps and 
  groups of them, with the work saved as it goes; publish workflows as templates, 
  which others run or use as steps (CAP-8).
- **Runs.** Run workflows and templates with values for their inputs and settings; 
  follow the progress of a run and cancel it (CAP-9).
- **Results and history.** Keep results (CAP-10); keep a history of runs (CAP-11); 
  repeat a run from the history (CAP-12); export results to files (CAP-13).
- **Accounts.** Sign in to a shared server with an account that the operator 
  creates.
- **API.** Use the functions above from other systems (CAP-14), except showing 
  results and saving them as images, which belong to the web interface.

The modules and what they provide:

| Module    | Provides                                         | Serves         |
| :-------- | :----------------------------------------------- | :------------- |
| M-XES     | import of event logs                             | CAP-1          |
| M-CSV     | import of event logs, export of tables           | CAP-2, CAP-13  |
| M-PNML    | import and export of Petri nets                  | CAP-17, CAP-13 |
| M-ALPHA   | discovery (alpha algorithm)                      | CAP-4          |
| M-REPLAY  | conformance checking, enhancement (token replay) | CAP-5, CAP-6   |
| M-STAT    | statistics                                       | CAP-7          |
| M-NETVIEW | process graphs of Petri nets                     | CAP-19         |
| M-PREVIEW | web previews of process graphs and tables        | CAP-10, CAP-19 |

The classes of users and the functions they work with. The table describes use, not 
permissions:

| User         | Functions                                                        |
| :----------- | :--------------------------------------------------------------- |
| U-1, expert  | file storage, workflows and templates, runs, results and history |
| U-2, analyst | file storage, runs of templates, results and history             |
| Integrator   | the same functions as U-1 and U-2, through the API               |
| Operator     | installation, site adaptation, accounts, backup and restore      |

#### 1.3.3 User characteristics

- **U-1. Process mining expert.** Knows process mining techniques and their terms, 
  and typically SQL and Python; rarely knows Rust. Prepares event data, composes 
  workflows and decides the inputs, settings and outputs of a template. The 
  requirements on building workflows assume this knowledge.
- **U-2. Business analyst.** Knows the business, its processes and its data, and 
  works with reports and statistics, but does not know process mining techniques or 
  their terms. Runs templates, gives them their inputs and settings, and reads the 
  results. This is why the requirements on running templates and on presenting 
  results ask for no process mining knowledge.
- **Integrator.** A software developer who connects another system to Stezhka 
  through its API, working from the API documentation alone. This is why the API is 
  documented as a deliverable in its own right.
- **Operator.** Installs and runs the system on Linux and creates accounts, from 
  the command line. Has no knowledge of process mining.

#### 1.3.4 Limitations

- **Development.** The first release is developed by one developer (C-2) as a 
  bachelor's qualification thesis, and is complete by the defence in spring or 
  early summer 2027 (C-1).
- **Interfaces to other applications.** XES support follows IEEE 1849-2016 (C-3); 
  the later revision of the standard is not available.
- **Higher-order languages.** The system is written in Rust, and its web interface 
  in TypeScript.
- **Parallel operation.** On a shared server, several users work with the system at 
  the same time; their runs proceed at the same time.
- **Audit functions.** The history of runs records what was run, when, on which 
  data and how it ended (CAP-11). On one person's own computer, the user who 
  started a run is that person; on a shared server, it is the account that started 
  the run.
- **Criticality.** The system informs decisions; it executes no actions in other 
  systems. A failure of the system affects no other system.
- **Security.** On one person's own computer, that person is the only user, and the 
  system offers no access control. On a shared server, the operator creates 
  accounts, and users sign in with them. Accounts have no roles: each account can 
  use every function. The files, workflows, runs and results of an account are 
  available to that account alone; published templates are available to every 
  account. Access control for other systems belongs to a later release.
- **Privacy.** The system neither anonymises nor pseudonymises event data. Whoever 
  brings event data in is responsible for its compliance with data protection rules.

### 1.4 Definitions

Terms shared with the vision [VIS] have the same meaning there.

- **Event log**: the recorded events of a process. Each event belongs to one 
  *case*, a single run of the process such as one order; it names an *activity*, 
  such as "Pay", and has a time or a position within its case.
- **Event data**: recorded events in any form, such as rows of a table or the 
  result of a database query. An event log is event data organised by case.
- **XES**: the IEEE standard format for exchanging event logs [XES].
- **Process model**: a description of the orders in which the activities of a 
  process may happen.
- **Petri net**: a process model drawn as places and transitions joined by arcs; 
  tokens in the places show which activities may happen next [BOOK].
- **Marking**: the tokens in the places of a Petri net. A case starts in the 
  initial marking and ends in the final marking.
- **Silent transition**: a transition of a Petri net that stands for no activity; 
  it leaves no event in an event log.
- **PNML**: the ISO standard format for exchanging Petri nets [PNML].
- **Variant**: a group of cases that run through the same activities in the same 
  order.
- **Case key**: the attributes whose values identify the case that an event belongs 
  to.
- **Order key**: the attribute whose values order the events of a case.
- **Activity key**: the attributes whose values give the activity of an event.
- **Analysis step**: one operation with defined inputs, outputs and settings, such 
  as importing event data, discovering a process model, checking conformance, 
  computing statistics or exporting a result.
- **Group**: analysis steps connected so that the outputs of some are the inputs of 
  others, with inputs, settings and outputs of its own, so that it serves as one 
  analysis step.
- **Module**: a part of the system that provides kinds of analysis steps, such as 
  importing event logs in one format or one technique of process discovery, or 
  previews.
- **Preview**: a view that shows a result of one kind in the user interface.
- **Platform**: the part of the system that keeps file storages, workflows, 
  templates, runs and results, and runs the analysis steps that modules provide and 
  shows results through their previews.
- **Data kind**: a kind of data that analysis steps exchange: a file, an event log, 
  a Petri net, a table or a process graph (3.1.7).
- **Process graph**: a process model prepared for display: nodes with labels, edges 
  between them, numbers and highlights. Its preview lays it out.
- **Import step**: an analysis step that turns the content of a source, such as a 
  stored file or a database, into an event log or a process model. Event logs from 
  different sources have one form.
- **Account**: the identity under which a user works with the system. Files, 
  workflows, runs and results belong to the account that created them.
- **File storage**: the files a user has uploaded into the system.
- **Workflow**: the group of analysis steps that a user builds.
- **Template**: a workflow published for others to run or to use as an analysis 
  step of their own workflows. A published template stays as it is until it is 
  published again.
- **Run**: one execution of a workflow or a template, with values for its inputs 
  and settings. A run produces results.
- **Result**: an output of the workflow or the template that a run executes, such 
  as a process model, statistics or a conformance report.
- **API**: the programming interface through which other systems use the system.
- **Operator**: a person who installs, configures and runs the system, creates 
  accounts and backs up the data the system keeps.
- **Integrator**: a software developer who connects another system to Stezhka 
  through its API.

Identifiers of items of the vision [VIS] have these prefixes: G- goals, U- classes 
of users, CAP- capabilities, QG- quality goals, C- constraints, SC- success 
criteria, R- risks, OI- open issues. A requirement of this specification has an 
identifier of the form GROUP-n. The requirements on the platform have groups such 
as FS for file storage; those of the module contract have the group STEP, and those 
of the data kinds DATA. A requirement on a module has the group M-CODE, where CODE 
names the module, as in M-CSV-3, so that it keeps its identifier when the module 
gets a specification of its own. TBD-n marks an item still to be determined, listed 
in appendix 5.4. An identifier is never renumbered and never reused; the groups 
IMP, ANL and M-SVG of earlier drafts are retired, and so are M-NETVIEW-5 and WF-12.

Each requirement has a priority: high, medium or low [29148]. Every requirement is 
necessary; the priority shows which requirements give way first, low before medium 
and medium before high, if the first release cannot meet all of them by the defence 
(C-1).

Requirements use "shall". Descriptive text uses "is" and "are"; "will" states facts 
about the future; "should" states goals, which are not requirements.

## 2. References

- [VIS] Stezhka, Vision, `docs/vision.md`, draft of 2026-11-30.
- [29148] ISO/IEC/IEEE 29148:2018, Systems and software engineering: Life cycle 
  processes: Requirements engineering.
- [830] IEEE Std 830-1993, IEEE Recommended Practice for Software Requirements 
  Specifications; superseded by [29148].
- [XES] IEEE Std 1849-2016, IEEE Standard for eXtensible Event Stream (XES) for 
  Achieving Interoperability in Event Logs and Event Streams.
- [PNML] ISO/IEC 15909-2:2011, Systems and software engineering: High-level Petri 
  nets: Part 2: Transfer format.
- [CSV] IETF RFC 4180, Common Format and MIME Type for Comma-Separated Values (CSV) 
  Files, October 2005.
- [HTTP] IETF RFC 9110, HTTP Semantics, June 2022.
- [UTF8] IETF RFC 3629, UTF-8, a transformation format of ISO 10646, November 2003.
- [GZIP] IETF RFC 1952, GZIP file format specification version 4.3, May 1996.
- [TIME] IETF RFC 3339, Date and Time on the Internet: Timestamps, July 2002.
- [SVG] W3C, Scalable Vector Graphics (SVG) 1.1 (Second Edition), W3C 
  Recommendation, 16 August 2011.
- [PNG] W3C, Portable Network Graphics (PNG) Specification (Second Edition), W3C 
  Recommendation, 10 November 2003.
- [JSON] IETF RFC 8259, The JavaScript Object Notation (JSON) Data Interchange 
  Format, December 2017.
- [OPENAPI] OpenAPI Initiative, OpenAPI Specification, version 3.1.0, February 2021.
- [TLS] IETF RFC 8446, The Transport Layer Security (TLS) Protocol Version 1.3, 
  August 2018.
- [ARGON2] IETF RFC 9106, Argon2 Memory-Hard Function for Password Hashing and 
  Proof-of-Work Applications, September 2021.
- [BPI2012] B. F. van Dongen, BPI Challenge 2012, 4TU.ResearchData, 2012, 
  doi:10.4121/uuid:3926db30-f712-4394-aebc-75976070e91f.
- [BPI2019] B. F. van Dongen, BPI Challenge 2019, 4TU.ResearchData, 2019, 
  doi:10.4121/uuid:d06aff4b-79f0-45e6-8ec8-e19730c248f1.
- [BOOK] W. M. P. van der Aalst, Process Mining: Data Science in Action, 2nd ed., 
  Springer, 2016.

## 3. Requirements

Each requirement begins with its identifier, its priority and the items of the 
vision it serves, as in **FS-1** (high; CAP-3). A requirement on what a user can do 
applies to the user interface and to the API alike (CAP-14).

Sections 3.1.1 to 3.1.5 state the functions of the platform, 3.1.6 the contract 
between the platform and the modules, 3.1.7 the kinds of data that steps exchange, 
and 3.1.8 the functions of each module of the first release. The section of a 
module refers only to the vision, the references, the module contract and the data 
kinds, so that it can become a specification of its own. Sections 3.2 to 3.7 give a 
requirement on a single module the group of that module.

### 3.1 Functions

#### 3.1.1 File storage

A file storage holds the files that one account has uploaded. It does not interpret 
them: import steps read event logs and process models from the files and check 
their content. A stored file does not change; to change a file, a user uploads a 
new one. A removed file stays in the file storage for the retention period, during 
which its owner can restore it; then the system purges it, deleting it for good.

- **FS-1** (high; CAP-3). The system shall store a file that a user uploads in the 
  file storage of the user's account.
- **FS-2** (high; CAP-3). The system shall store an uploaded file only after its 
  upload has completed.
- **FS-3** (high; CAP-3). When the storage of the computer cannot hold an uploaded 
  file, the system shall reject the upload with a message that says so.
- **FS-4** (high; CAP-11, QG-1). The system shall give each uploaded file an 
  identifier that is unique among the files the system has stored, purged files 
  included.
- **FS-5** (high; QG-1). The system shall keep the content of a stored file 
  unchanged.
- **FS-6** (high; CAP-3). The system shall show a user the files of the user's file 
  storage, each with the name under which it was uploaded, its size and the time of 
  its upload.
- **FS-7** (high; CAP-3). The system shall make a file available only to the 
  account that uploaded it.
- **FS-8** (high; CAP-3). The system shall remove a file from the file storage at 
  the request of the account that owns the file.
- **FS-9** (high; CAP-3). The system shall show a user the removed files of the 
  user's file storage, each with the time at which the system will purge it.
- **FS-10** (high; CAP-3, SC-7). The system shall restore a removed file at the 
  request of its owner until the file is purged.
- **FS-11** (high; CAP-12, SC-7). The system shall keep the identifier, the name 
  and the content of a file when the file is restored.
- **FS-12** (high; CAP-3). The system shall purge a removed file once the retention 
  period has passed since its removal.
- **FS-13** (medium; CAP-3). The system shall take the retention period from its 
  configuration, which the operator sets at installation (1.3.1). The default 
  retention period is TBD-1.
- **FS-14** (high; CAP-3, SC-7). When a run is to read a removed file, the system 
  shall end the run as failed, with a message that names the file and the time 
  until which its owner can restore it.
- **FS-15** (high; SC-7). When a run is to read a purged file, the system shall end 
  the run as failed, with a message that names the file and states that it has been 
  purged.
- **FS-16** (medium; CAP-9). The system shall let a run that started before a file 
  was removed read the file until the run ends.

#### 3.1.2 Workflows, groups and templates

A step of a workflow is either a step that a module provides or a group. A group 
holds connected steps and has inputs, settings and outputs of its own, so that it 
serves as one step: its inputs feed inputs of the steps inside it, its settings are 
settings of those steps made its own, and its outputs are outputs of those steps. A 
group may hold groups. A workflow is the group that a user builds, and the working 
object of that user: it has no history of versions, and the system keeps its 
current state. A workflow holds no files; files reach it through its inputs when it 
runs.

Publishing a workflow makes a template, a copy of the workflow that does not change 
until the workflow is published again. A template runs on its own or serves as a 
step of other workflows. A workflow refers to the templates that it holds as steps; 
a template holds copies of them.

Workflows:

- **WF-1** (high; CAP-8). The system shall let a user create a workflow with a name.
- **WF-2** (high; CAP-8). The system shall let the owner of a workflow add analysis 
  steps to it, remove them and change their settings.
- **WF-3** (high; CAP-8). The system shall let the owner of a workflow connect an 
  output of one step to an input of another.
- **WF-4** (high; CAP-8). The system shall connect an output only to an input of 
  the same data kind (3.1.7).
- **WF-5** (high; CAP-8). The system shall reject a connection that would make a 
  step depend on its own output.
- **WF-6** (high; CAP-8). The system shall save each change to a workflow when the 
  user makes it.
- **WF-7** (high; CAP-8). The system shall show a user the workflows of the user's 
  account.
- **WF-8** (medium; CAP-8). The system shall delete a workflow at the request of 
  its owner, leaving the template published from it unchanged.

Groups. A workflow is a group, so these requirements apply to it as well.

- **WF-17** (high; CAP-8). The system shall let the owner of a workflow put steps 
  of the workflow into a group, which takes their place as one step.
- **WF-18** (medium; CAP-8). The system shall let the owner of a workflow take the 
  steps of a group out of it, into the group that holds it.
- **WF-19** (high; CAP-8). The system shall let the owner of a workflow make an 
  input of a step inside a group an input of the group.
- **WF-20** (high; CAP-8). The system shall let the owner of a workflow make an 
  output of a step inside a group an output of the group.
- **WF-13** (high; CAP-8). The system shall let the owner of a workflow make a 
  setting of a step inside a group a setting of the group.
- **WF-14** (high; G-1, U-2). The system shall let the owner of a workflow give 
  each input, setting and output of a group a name and a description, and give the 
  template of the workflow a name and a description.

Templates:

- **WF-9** (high; CAP-8, G-2). The system shall publish a workflow at the request 
  of its owner as a template, a copy of the workflow as it is at that time.
- **WF-10** (high; CAP-8, SC-13). The system shall keep a template unchanged until 
  its owner publishes the workflow again.
- **WF-11** (high; CAP-8, SC-5). When the owner publishes a workflow again, the 
  system shall replace the content of its template with a copy of the workflow as 
  it is at that time, keeping the identity and the name of the template.
- **WF-21** (high; CAP-8, SC-16). The system shall let the owner of a workflow add 
  a published template to the workflow as a step, with the inputs, settings and 
  outputs of the template.
- **WF-22** (high; CAP-8, SC-16). For a template that a workflow holds as a step, 
  the system shall use the content with which the template was last published.
- **WF-23** (high; CAP-8, SC-13, SC-16). When it publishes a workflow, the system 
  shall copy into the template the content of the templates that the workflow holds 
  as steps.
- **WF-15** (high; CAP-8, G-1). The system shall show each account the published 
  templates, each with its name, its description, its author and the time when it 
  was last published.
- **WF-16** (medium; CAP-8). The system shall withdraw a template at the request of 
  its owner.

#### 3.1.3 Runs

A run executes a copy of the configuration that its workflow or template had when 
the run started, with the values of its inputs and settings. Once started, a run 
proceeds without user interaction and ends in one of three outcomes: completed, 
failed or cancelled.

- **RUN-1** (high; CAP-9). The system shall start a run of a workflow at the 
  request of its owner, with the values of the inputs and settings of the workflow 
  that the owner gives.
- **RUN-2** (high; CAP-9, G-1). The system shall start a run of a published 
  template at the request of an account, with the values of the inputs and settings 
  of the template that the account gives.
- **RUN-3** (high; CAP-9, SC-2). The system shall offer as values of an input of 
  the data kind file the files of the file storage of the account that starts the 
  run.
- **RUN-4** (high; CAP-9). The system shall refuse to start a run until each input 
  and each setting of the workflow or the template has a value, each input of a 
  step inside it has a connection and the settings of each step are valid, and 
  shall show what is missing or wrong.
- **RUN-5** (high; CAP-9, SC-13, QG-1). The system shall run the configuration that 
  the workflow or the template had when the run started, including the content of 
  the templates that it holds as steps.
- **RUN-6** (high; CAP-9). The system shall continue a run when the user who 
  started it leaves the user interface.
- **RUN-7** (high; CAP-9). The system shall let a user start a run while other runs 
  proceed.
- **RUN-8** (high; CAP-9, SC-3). The system shall show the progress of a run: the 
  steps that have completed, the steps that are running and the steps that are 
  still to run.
- **RUN-9** (high; CAP-9, SC-3). The system shall cancel a run at the request of 
  the account that started it.
- **RUN-10** (medium; CAP-10). The system shall keep the results that were complete 
  when a run failed or was cancelled.
- **RUN-11** (medium; CAP-11). When the system starts after it stopped during a 
  run, it shall end the run as failed, with a message that the system stopped.

#### 3.1.4 Results and history

The results of a run are the outputs of the workflow or the template that the run 
executes; the outputs of the steps inside it are not results. An output that is an 
event log serves the workflows that hold a template as a step, and is not kept. The 
system records each run in the history of the account that started it. The record 
holds a copy of the configuration that the run used, so that the run can be 
repeated.

- **RES-1** (high; CAP-10, SC-4). The system shall keep the results of each run 
  across restarts of the system.
- **RES-2** (high; CAP-10, CAP-19). The system shall show a result through a 
  preview that a module provides for the data kind of the result.
- **RES-3** (high; CAP-11, QG-1). The system shall record in the history, for each 
  run: the workflow or the template, a copy of its configuration, the values of its 
  inputs and settings, the files it read, the versions of the modules of its steps, 
  the account that started it, the times of its start and its end, its outcome, and 
  the messages and warnings of its steps.
- **RES-4** (high; CAP-11, SC-4). The system shall show an account the history of 
  its runs, each with its workflow or template, the time of its start and its 
  outcome.
- **RES-5** (high; CAP-11, SC-5). The system shall show the record of a run from 
  the history at the request of the account that started the run.
- **RES-6** (high; CAP-12, SC-5, SC-6). The system shall repeat a run from the 
  history at the request of the account that started it, as a new run with the 
  recorded configuration and the recorded values of its inputs and settings.
- **RES-7** (high; CAP-12, QG-1). Before a repeated run starts, the system shall 
  show the modules whose versions differ from the recorded ones, and shall start 
  the run only after the user confirms it.
- **RES-8** (high; CAP-13, SC-8). The system shall export a result to a file at the 
  request of the account that started the run, in a format that a module provides 
  for the data kind of the result.
- **RES-9** (high; CAP-13, SC-8). The system shall provide at least one export 
  format for each data kind of results other than process graphs, which their 
  previews save as images.
- **RES-11** (high; CAP-10, G-1). The system shall discard the outputs of the steps 
  inside a workflow or a template that are not its outputs.
- **RES-10** (medium; CAP-10). The system shall show a result of a data kind that 
  no module previews by its name and data kind, and offer its exports.

#### 3.1.5 Accounts

On a shared server, users work under accounts that the operator creates. On one 
person's own computer, the system has one account.

- **ACC-1** (high; U-1, U-2). The system shall let the operator create an account 
  with a name and a password from the command line.
- **ACC-2** (high; U-1, U-2). On a shared server, the system shall let a user sign 
  in with the name and the password of an account, and sign out.
- **ACC-3** (medium; U-1, U-2). The system shall let a user change the password of 
  the user's account.
- **ACC-4** (medium; U-1, U-2). The system shall let the operator set a new 
  password for an account from the command line.
- **ACC-5** (high; U-1). On one person's own computer, the system shall let the 
  person work without signing in.
- **ACC-6** (high; U-1, U-2). The system shall let each account use each function 
  of the platform.
- **ACC-7** (high; U-2). The system shall make the workflows, runs and results of 
  an account available only to that account.

#### 3.1.6 Module contract

Each analysis step that is not a group, each export and each preview comes from a 
module. The platform runs the steps and shows the previews without knowing what 
they compute; this section states what each module gives the platform and what the 
platform gives a module. A preview belongs to one user interface; the previews of 
the first release belong to the web interface. A module has one version for all its 
steps.

- **STEP-1** (high; CAP-8, QG-4). Each module shall declare, for each kind of step 
  that it provides, the data kinds of the inputs and the outputs of the step, and 
  its settings.
- **STEP-2** (high; CAP-8). Each module shall check the settings of its steps and 
  name each setting that is wrong.
- **STEP-3** (high; QG-1). Each module shall have a version that changes whenever a 
  step of the module may give a different result for the same inputs and settings.
- **STEP-4** (high; QG-1). Each module shall give equal results for equal inputs, 
  equal settings and an equal version of the module.
- **STEP-5** (high; QG-3). When a step cannot use its inputs, the module shall end 
  the step with an error whose message says why and where: the position in a file, 
  or the trace and the position of an event in it.
- **STEP-6** (high; CAP-9, CAP-11). When a step ends with an error, the system 
  shall end the run as failed and record the message.
- **STEP-7** (high; CAP-11). Each module shall report the warnings of a step, each 
  with the number of events, rows or other items it concerns.
- **STEP-8** (high; CAP-9, SC-3). Each module shall stop a step when its run is 
  cancelled.
- **STEP-9** (high; SC-2). The system shall give an input of the data kind file the 
  file that the run names for it, from the file storage of the account that started 
  the run.
- **STEP-10** (high; QG-3, SC-10). The documentation of each module shall state the 
  limitations of its steps and their results on a set of inputs whose results are 
  known.
- **STEP-11** (high; QG-3, SC-10). Each module shall give the results that its 
  documentation states for that set of inputs.
- **STEP-12** (high; CAP-13, QG-4). Each module that provides an export shall 
  declare the data kind and the format of the export.
- **STEP-13** (high; CAP-19, QG-4). Each module that provides a preview shall 
  declare the data kind that the preview shows.
- **STEP-14** (high; CAP-19, QG-1). Each preview shall show equal data in the same 
  way.

#### 3.1.7 Data kinds and shared settings

Steps exchange data of five kinds: files, which reach a workflow or a template 
through its inputs when it runs; event logs, Petri nets and tables, which steps 
compute with; and process graphs, which are prepared for display. A process graph 
leaves its layout to the preview that shows it. A module that reads or produces a 
kind follows its definition here, so that the steps of different modules connect. 
Nested attributes [XES] are not part of an event log.

- **DATA-1** (high; CAP-1, CAP-2). An event log shall hold attributes of the log 
  and traces, each trace with attributes of its own and an ordered sequence of 
  events with attributes.
- **DATA-2** (high; CAP-1, CAP-2). The values of the attributes of an event log 
  shall have the types that [XES] defines.
- **DATA-3** (high; CAP-1, CAP-2, QG-1). The date-times of an event log shall be in 
  UTC; a module that reads a date-time without an offset shall take it as UTC.
- **DATA-4** (high; SC-1). Modules that produce event logs shall turn files that 
  hold the same traces, events and attribute values into equal event logs, whatever 
  the formats of the files.
- **DATA-5** (high; CAP-4, CAP-5, CAP-17). A Petri net shall have places, 
  transitions, arcs from places to transitions and from transitions to places, an 
  initial marking and a final marking. Each transition stands for one activity or 
  is silent.
- **DATA-6** (high; CAP-6). A Petri net shall be able to carry named numbers for 
  its places, transitions and arcs.
- **DATA-7** (high; CAP-5, CAP-7, CAP-13). A table shall have a name, named 
  columns, and rows of values of the types that [XES] defines, lists excepted.
- **DATA-8** (high; CAP-4, CAP-5, CAP-6, CAP-7). A step that works with activities 
  shall take the activity of an event from the values of the activity key that its 
  settings state.
- **DATA-9** (high; CAP-4, CAP-5, CAP-6, CAP-7). A module shall reject the settings 
  of a step that works with activities when they state no activity key.
- **DATA-10** (high; CAP-4, CAP-5, CAP-6, CAP-7). When an event lacks a value of 
  the activity key, the module shall end the step with an error that names the 
  trace, the position of the event in it and the attribute.
- **DATA-12** (high; CAP-3, SC-2). A file shall hold the name and the content of a 
  file of a file storage.
- **DATA-11** (high; CAP-19). A process graph shall hold nodes, each with a label, 
  one of the types activity, silent activity and state, and optionally a start or 
  an end mark; edges between nodes, each optionally with a weight; and numbers and 
  highlights for its nodes and edges.

#### 3.1.8 Modules

The first release has the modules below. The section of each module states what the 
module serves, its steps with their inputs, outputs and settings, or its previews, 
and its requirements.

##### M-XES: XES files

Serves: CAP-1. Steps: import of an event log, with a file as its input and an event 
log as its output.

- **M-XES-1** (high; CAP-1, C-3). The module shall read event logs from XES files 
  that follow [XES].
- **M-XES-2** (high; CAP-1). When a file does not follow [XES], the module shall 
  end the step with an error that names the line and the column of the problem.
- **M-XES-3** (low; CAP-1). The module shall read XES files compressed with gzip 
  [GZIP].
- **M-XES-4** (high; CAP-1). The module shall form the traces of the event log from 
  the traces of the file, keeping the order of the traces and the order of the 
  events within each trace.
- **M-XES-5** (high; CAP-1). The module shall keep the attributes of the log, of 
  its traces and of their events.
- **M-XES-6** (medium; CAP-1). The module shall leave out of the event log the 
  events of the file that belong to no trace, and report their number in a warning.
- **M-XES-7** (medium; CAP-1). The module shall leave out nested attributes, which 
  describe other attributes [XES], and report their number in a warning.

##### M-CSV: CSV files

Serves: CAP-2, CAP-13. Steps: import of an event log, with a file as its input, the 
settings below and an event log as its output; export of a table to a CSV file.

Import:

- **M-CSV-1** (high; CAP-2). The module shall read event logs from CSV files that 
  follow [CSV], are encoded in UTF-8 [UTF8] and have a header row.
- **M-CSV-2** (high; CAP-2). When a file does not follow [CSV] or is not encoded in 
  UTF-8, the module shall end the step with an error that names the line of the 
  problem.
- **M-CSV-3** (high; CAP-2). The module shall take as settings of an import step 
  the columns to read and, for each column, the attribute it becomes, the type of 
  its values and whether it describes the event or its trace. The types are those 
  of [XES] except list; a date-time may come with the format of its text.
- **M-CSV-4** (high; CAP-2). The module shall take as settings of an import step 
  the case key and, optionally, the order key.
- **M-CSV-5** (high; CAP-2). The module shall reject settings in which the case key 
  is empty, two columns become the same attribute, the case key or the order key 
  names an attribute that no column becomes, or the order key names an attribute of 
  the trace.
- **M-CSV-6** (high; SC-2). The module shall ignore the columns of a file that the 
  settings do not name.
- **M-CSV-7** (high; SC-2, R-5). When a file lacks a column that the settings name, 
  the module shall end the step with an error that names the column.
- **M-CSV-8** (high; CAP-2). The module shall form one trace from the rows with 
  equal values of the case key, and place the traces in the order of their first 
  rows.
- **M-CSV-9** (high; CAP-2). The module shall order the events of a trace by the 
  values of the order key, keeping the order of the file for equal values and for 
  settings that name no order key.
- **M-CSV-10** (medium; CAP-2). The module shall leave out of the event log the 
  rows that lack a value of the case key, and report their number in a warning.
- **M-CSV-11** (medium; CAP-2). The module shall place an event that lacks a value 
  of the order key last in its trace, and report the number of such events in a 
  warning.
- **M-CSV-12** (high; CAP-2). When a column that describes the trace has different 
  values in the rows of one trace, the module shall end the step with an error that 
  names the line, the column and both values.
- **M-CSV-13** (high; CAP-2). When a cell holds text that is not a value of the 
  type of its column, the module shall end the step with an error that names the 
  line, the column, the text and the type.
- **M-CSV-14** (high; CAP-2). The module shall take an empty cell as an absent 
  value of its attribute.

Export:

- **M-CSV-15** (high; CAP-13, SC-8). The module shall export a table to a CSV file 
  that follows [CSV], is encoded in UTF-8 and has a header row with the names of 
  the columns.
- **M-CSV-16** (medium; CAP-13). The module shall write date-times in the format 
  that [TIME] defines, in UTC.

##### M-PNML: PNML files

Serves: CAP-17, CAP-13. Steps: import of a Petri net, with a file as its input and 
a Petri net as its output; export of a Petri net to a PNML file.

The import step checks that the file holds a net that the system can use. It does 
not check how the net behaves, for example whether each case can reach the final 
marking; that is the task of a separate step. It keeps silent transitions and 
transitions that stand for the same activity: whether a technique can use them is 
for the module of the technique to decide.

Import:

- **M-PNML-1** (high; CAP-17). The module shall read Petri nets from PNML files 
  that follow [PNML] and hold one place/transition net.
- **M-PNML-2** (high; CAP-17, SC-14). When a file does not follow [PNML] or the 
  module rejects the net in it, the module shall end the step with an error that 
  names the file and the reason.
- **M-PNML-3** (high; CAP-17). The module shall take the initial marking and the 
  final marking of the net from the file, in the forms that TBD-2 lists.
- **M-PNML-4** (high; CAP-17). The module shall reject a net whose file states no 
  initial marking or no final marking.
- **M-PNML-5** (high; CAP-17). The module shall take the name of a transition as 
  the activity it stands for, and keep a transition that the file marks as standing 
  for no activity as a silent transition, in the forms that TBD-2 lists.
- **M-PNML-6** (medium; CAP-17). The module shall reject a net that has an arc of a 
  weight other than one.

Export:

- **M-PNML-7** (high; CAP-13, SC-8). The module shall export a Petri net to a PNML 
  file that follows [PNML], with the final marking and the silent transitions in 
  the forms that TBD-2 lists.
- **M-PNML-8** (high; CAP-13, CAP-17). The module shall read a PNML file that it 
  exported into a Petri net equal to the exported one.

##### M-ALPHA: alpha algorithm

Serves: CAP-4. Steps: discovery of a Petri net, with an event log as its input, a 
Petri net as its output and the activity key as its setting.

- **M-ALPHA-1** (high; CAP-4). The module shall discover from an event log a Petri 
  net with an initial marking and a final marking by the alpha algorithm [BOOK, 
  Sect. 6.2].
- **M-ALPHA-2** (high; QG-3, SC-10). The module shall give, for the event logs L1 
  to L9 of [BOOK, Sect. 6.2], the Petri nets that [BOOK] gives for them, including 
  those that show the limitations of the algorithm.
- **M-ALPHA-3** (high; CAP-4). When a trace of the event log has no events, the 
  module shall end the step with an error that names the trace.

##### M-REPLAY: token replay

Serves: CAP-5, CAP-6. Steps: conformance checking, with an event log and a Petri 
net as its inputs and tables and a Petri net with numbers as its outputs; 
enhancement, with the same inputs and a Petri net with numbers and a table as its 
outputs. Both steps take the activity key as their setting.

The Petri net is discovered in the same run or imported.

- **M-REPLAY-1** (high; CAP-5, CAP-6). The module shall replay the cases of the 
  event log on the Petri net by token replay [BOOK, Sect. 8.2].
- **M-REPLAY-2** (high; CAP-5). The module shall report, for each variant of the 
  event log, its activities, its number of cases and its fitness from 0 to 1 as 
  [BOOK, Sect. 8.2] defines it.
- **M-REPLAY-3** (high; CAP-5). The module shall report the fitness of the event 
  log as a whole.
- **M-REPLAY-4** (high; CAP-5). The module shall report, for each activity of the 
  model, the number of cases in which the activity happened where the model did not 
  allow it.
- **M-REPLAY-5** (high; CAP-5). The module shall report, for each place of the 
  model, the number of cases that ended with a token left in it, together with the 
  activities that could have taken the token.
- **M-REPLAY-6** (high; CAP-5, SC-14). The module shall report the activities of 
  the event log for which the model has no transition, each with its number of 
  events, and the activities of the model that do not occur in the event log.
- **M-REPLAY-7** (high; CAP-6). The module shall give each transition of the Petri 
  net the number of times it occurred during the replay.
- **M-REPLAY-8** (medium; CAP-6). The module shall give each arc of the Petri net 
  the number of times a token passed along it during the replay.
- **M-REPLAY-9** (low; CAP-6). When the events have the date-times that [XES] 
  defines for the time of an event, the module shall give each place the mean time 
  that tokens stayed in it.
- **M-REPLAY-10** (high; CAP-13). The module shall also output the numbers that it 
  gives the Petri net as a table.
- **M-REPLAY-11** (high; CAP-5, CAP-6). When the Petri net has silent transitions 
  or several transitions that stand for one activity, the module shall end the step 
  with an error that names those transitions (TBD-3).
- **M-REPLAY-12** (high; CAP-5, CAP-19). The conformance step shall also output the 
  Petri net with, for each transition, the number of cases in which its activity 
  happened where the model did not allow it, and, for each place, the number of 
  cases that ended with a token left in it.

##### M-STAT: statistics

Serves: CAP-7. Steps: statistics of an event log, with an event log as its input, 
tables as its outputs and the activity key as its setting.

- **M-STAT-1** (high; CAP-7). The module shall compute the numbers of cases, 
  events, activities and variants of the event log.
- **M-STAT-2** (high; CAP-7). The module shall list the variants of the event log, 
  each with its activities, its number of cases and its share of the cases, in 
  descending order of the number of cases.
- **M-STAT-3** (medium; CAP-7). The module shall list the activities of the event 
  log, each with its number of events and the number of cases in which it occurs.
- **M-STAT-4** (medium; CAP-7). When the events have the date-times that [XES] 
  defines for the time of an event, the module shall compute the earliest and the 
  latest date-time of the event log, and the shortest, mean, median and longest 
  duration of a case, from its first event to its last.
- **M-STAT-5** (medium; CAP-7). The module shall leave out of the durations the 
  cases in which an event lacks a date-time, and report the number of such cases.

##### M-NETVIEW: process graphs of Petri nets

Serves: CAP-19. Steps: preparation of a process graph, with a Petri net as its 
input, a process graph as its output, and as its settings the numbers to attach, 
the numbers to highlight by and the number that gives the edges their weight.

- **M-NETVIEW-1** (high; CAP-19). The module shall turn a Petri net into a process 
  graph in which each place is a node of the type state, each transition a node of 
  the type activity labelled with its activity, each silent transition a node of 
  the type silent activity, and each arc an edge.
- **M-NETVIEW-2** (high; CAP-19). The module shall give a start mark to the nodes 
  of the places that hold tokens in the initial marking, and an end mark to the 
  nodes of the places of the final marking.
- **M-NETVIEW-3** (high; CAP-6, CAP-19). The module shall attach to each node and 
  edge the numbers of the Petri net that the settings name.
- **M-NETVIEW-4** (high; CAP-5, CAP-19, SC-15). The module shall highlight each 
  node and edge for which a number that the settings name is greater than zero.
- **M-NETVIEW-6** (low; CAP-6, CAP-19). The module shall give each edge, as its 
  weight, the number that the settings name.

##### M-PREVIEW: previews in the web interface

Serves: CAP-10, CAP-19. Previews, in the web interface: process graphs; tables.

- **M-PREVIEW-1** (high; CAP-19, SC-15). The module shall show a process graph with 
  its labels, marks, numbers and highlights, drawing nodes of the type state as 
  circles, of the type activity as rectangles and of the type silent activity as 
  filled rectangles.
- **M-PREVIEW-5** (high; CAP-19). The module shall lay out a process graph so that 
  each edge leads from left to right, except edges that close a loop.
- **M-PREVIEW-2** (medium; CAP-19). The module shall let the user zoom and move a 
  process graph.
- **M-PREVIEW-6** (high; CAP-19, SC-15). The module shall save a process graph, as 
  it is shown, as a PNG file [PNG].
- **M-PREVIEW-7** (medium; CAP-19). The module shall save a process graph, as it is 
  shown, as an SVG file [SVG].
- **M-PREVIEW-8** (low; CAP-6, CAP-19). The module shall draw each edge with a 
  width that grows with its weight.
- **M-PREVIEW-3** (high; CAP-10). The module shall show a table with its name, its 
  columns and its rows.
- **M-PREVIEW-4** (medium; CAP-10). The module shall let the user sort the rows of 
  a table by a column.

### 3.2 Performance

The figures below hold on the reference machine: a computer with an Intel Core 
i7-1185G7 processor (4 cores, 8 threads), 32 GB of memory and an NVMe solid-state 
drive, running Linux. The reference event logs are BPI Challenge 2012 [BPI2012] and 
BPI Challenge 2019 [BPI2019], each as an XES file and as a CSV file. The reference 
workflow is the workflow of SC-1. Section 3.8 gives the measurements from which the 
figures were set.

- **PRF-1** (high; QG-2, SC-12). On the reference machine, a run of the reference 
  workflow on BPI Challenge 2012 shall complete within 1 minute.
- **PRF-2** (high; QG-2, SC-12, R-1). On the reference machine, a run of the 
  reference workflow on BPI Challenge 2019 shall complete within 10 minutes.
- **PRF-3** (high; QG-2, R-1). During the run of PRF-2, the system shall use at 
  most 8 GB of memory.
- **PRF-4** (high; CAP-3, R-1). The system shall store uploaded files of up to 1 GB.
- **PRF-5** (high; CAP-9, SC-3). The system shall stop a cancelled run within 5 
  seconds of the cancellation.
- **PRF-6** (medium; U-1, U-2). The web interface shall respond within 1 second to 
  95 % of the user actions that do not start a run, upload a file or save a file.
- **PRF-7** (medium; U-1, U-2). On the reference machine as a shared server, the 
  system shall meet PRF-6 for 10 users who work with it at the same time.

### 3.3 Usability

- **USE-1** (high; G-1, U-2, SC-2). Each of at least three people without process 
  mining knowledge, given only the template of SC-2 with its names and 
  descriptions, shall run it on a file of their own and find its results without 
  help within 15 minutes.
- **USE-2** (high; G-1, U-2). Before a run of a template starts, the system shall 
  show the name and the description of the template and of each of its inputs, 
  settings and outputs.
- **USE-3** (high; U-1, U-2). Each error message shall name what it concerns, such 
  as the step, the file, the line and the column, and say what the user can do 
  about it.
- **USE-4** (medium; U-1, U-2). The texts of the web interface shall be in English 
  and kept apart from the code, so that a translation adds a language without 
  changes to the code.

### 3.4 Interfaces

The formats of the files that the system reads and writes are stated in the 
sections of the modules (3.1.8).

User interface:

- **IF-1** (high; U-1, U-2). The system shall offer its user interface as a web 
  interface that works in the versions of Firefox and of Chromium-based browsers 
  released in the 12 months before the release of the system.
- **IF-2** (high; CAP-8, SC-1). The web interface shall show a workflow as a graph 
  of steps and connections, in which the user adds, connects and groups steps.

API:

- **IF-3** (high; CAP-14, SC-9). The system shall offer an API over HTTP [HTTP] 
  with the functions of the platform, except showing results and saving them as 
  images.
- **IF-4** (high; CAP-14, SC-9). The documentation of the API shall describe each 
  operation with its inputs, outputs and errors, and give an example of its use.
- **IF-5** (medium; CAP-14). The system shall describe its API in a 
  machine-readable form [OPENAPI].
- **IF-6** (high; CAP-14). The API shall exchange data as JSON [JSON], and files as 
  they are.
- **IF-7** (high; CAP-14). The API shall carry a version number, whose major part 
  changes with each change that can break existing clients.
- **IF-8** (high; CAP-14). Until access control for other systems arrives in a 
  later release, the system shall accept requests of other systems to the API only 
  from the computer it runs on.

Operator interface:

- **IF-9** (high; Operators). The system shall offer the operator a command-line 
  interface to start and stop the system, to set the mode, the network address, the 
  location of the data and the retention period of removed files, and to create 
  accounts and set their passwords.

### 3.5 Logical data

The system keeps its data in the data location that the operator chooses (1.3.1).

- **DB-1** (high; CAP-3, CAP-8, CAP-10, CAP-11). The system shall keep accounts, 
  the files of file storages, workflows, templates, run records and results.
- **DB-2** (high; CAP-3, CAP-11). The system shall keep, for each file, its 
  identifier, its name, its size, its owner, the time of its upload and, for a 
  removed file, the time of its removal.
- **DB-3** (high; CAP-11, SC-7). The system shall keep in a run record the 
  identifiers and the names of the files that the run read, after those files are 
  purged.
- **DB-4** (high; CAP-10, CAP-11). The system shall keep run records and results 
  without a time limit.
- **DB-5** (high; U-1, U-2). Each file, workflow, run record and result shall 
  belong to one account, and each template to the account that published it.
- **DB-6** (high; Operators). The system shall keep all its data in the data 
  location, so that a copy of that location made while the system is stopped is a 
  complete backup, and putting the copy back restores the system.

### 3.6 Design constraints

In the first release, modules are built into the system: adding a module means 
building the system anew. The modules follow the standards named in their sections 
(3.1.8).

- **DC-1** (high; C-2, R-3). The platform and the modules of the first release, 
  except the previews, shall be written in Rust.
- **DC-2** (high; C-2). The web interface and its previews shall be written in 
  TypeScript.
- **DC-3** (high; C-1). The system shall run on Linux on 64-bit x86 processors.
- **DC-4** (high; Product statement). The source code shall be published under a 
  permissive open-source licence.

### 3.7 Software system attributes

Reliability:

- **QA-1** (high; CAP-10, SC-4). After a restart, planned or after a failure of the 
  computer, the system shall keep each file, workflow, template, run record and 
  result whose saving had completed before the restart.

Security:

- **QA-2** (high; U-1, U-2). The system shall store passwords only as salted hashes 
  made with Argon2id [ARGON2].
- **QA-3** (medium; U-1, U-2). On a shared server, the web interface shall be 
  reachable over TLS 1.3 [TLS].
- **QA-4** (medium; U-1, U-2). The system shall end a session that has been 
  inactive for 8 hours.

Maintainability:

- **QA-5** (high; QG-4, SC-11, G-3). A module shall depend on the platform only 
  through the module contract (3.1.6) and the data kinds (3.1.7).
- **QA-6** (medium; QG-3). Each public item of the code of the platform and of the 
  modules shall have documentation.

### 3.8 Supporting information

Reference measurements of 2026-11-30, on the reference machine: the core library in 
a release build, importing each log from a CSV file and discovering a Petri net 
with the alpha algorithm. The figures are the median of three runs. The import from 
XES files, conformance checking, enhancement, statistics and the platform did not 
exist yet; the figures of 3.2 leave room for them.

| Log       |   Cases |    Events | CSV file | Import | Discovery | Peak memory |
| :-------- | ------: | --------: | -------: | -----: | --------: | ----------: |
| [BPI2012] |  13 087 |   262 200 |    18 MB | 0.39 s |    0.08 s |      152 MB |
| [BPI2019] | 251 734 | 1 595 923 |   114 MB | 1.64 s |    0.30 s |      895 MB |

## 4. Verification

### 4.1 Methods

The requirements are verified by the four methods of [29148]:

- **Test (T).** An automated test runs the system, a module or the API with given 
  inputs and compares the outputs with the expected ones. The tests belong to the 
  source code and run before each release.
- **Demonstration (D).** A person carries out a scenario in the web interface or 
  through the API and compares what happens with the expected response. 
  Demonstrations are recorded on video.
- **Inspection (I).** An examination of the code, the documentation or the files 
  that the system produces, against this specification and the standards it refers 
  to.
- **Analysis (A).** A measurement under stated conditions, with the results 
  compared to the figures of this specification.

The developer verifies the first release on the reference machine (3.2) before the 
defence (C-1). Demonstrations use the reference event logs, and process models made 
by ProM and by PM4Py. The usability test of USE-1 needs people without process 
mining knowledge.

### 4.2 Acceptance

Each success criterion of the vision is an acceptance scenario of the first release:

- **SC-1 to SC-8 and SC-13 to SC-16**: D, in the web interface.
- **SC-9**: D, by a program that uses the API and is written from the API 
  documentation alone.
- **SC-10**: T, with the event logs whose results [BOOK] gives (M-ALPHA-2, 
  M-REPLAY).
- **SC-11**: D and I: a second module for one of the families is added, such as 
  conformance checking by comparing footprints [BOOK, Sect. 8.4], and an inspection 
  of the changes shows that no existing module changed.
- **SC-12**: A, as PRF-1 and PRF-2.

### 4.3 Requirements

A requirement on what a user can do (section 3) is tested through the API (T) and 
demonstrated in the web interface within the acceptance scenarios (D). The list 
below names the methods for each group, and the exceptions.

Platform:

- **FS-1 – FS-16**: T. FS-12 with a retention period shortened in the configuration 
  of the test.
- **WF-1 – WF-23**: T. WF-6 and WF-17 to WF-20 also D, in the graph editor (IF-2).
- **RUN-1 – RUN-11**: T. RUN-6: D, by closing the browser during a run. RUN-11: T, 
  by stopping the process of the system during a run and starting it again.
- **RES-1 – RES-11**: T. RES-2 and RES-10: D.
- **ACC-1 – ACC-7**: T. ACC-5: D, in the mode for one person's own computer.

Module contract and data kinds:

- **STEP-1 – STEP-14**: T, by a contract test that runs against each module. 
  STEP-3: I, of the versions of the modules against the changes between releases. 
  STEP-10: I, of the documentation of each module.
- **DATA-1 – DATA-12**: T. DATA-4 with both reference logs as XES files and as CSV 
  files.

Modules:

- **M-XES**: T, with the reference logs and with files that break [XES] in known 
  ways.
- **M-CSV**: T, with the reference logs as CSV files and with a file that breaks 
  each rule of M-CSV-5 to M-CSV-14.
- **M-PNML**: T, with PNML files exported by ProM and by PM4Py (TBD-2), and with a 
  round trip (M-PNML-8).
- **M-ALPHA**: T, with the event logs L1 to L9 of [BOOK, Sect. 6.2].
- **M-REPLAY**: T, with the event logs and the Petri nets of [BOOK, Sect. 8.2], for 
  which the book gives the fitness and the tokens left in places.
- **M-STAT**: T, with small event logs whose figures are counted by hand, and with 
  the reference logs, against the figures that PM4Py computes for them.
- **M-NETVIEW**: T.
- **M-PREVIEW**: D. M-PREVIEW-5: I, of the process graphs of the reference 
  workflow. M-PREVIEW-6 and M-PREVIEW-7: I, of the saved images against what the 
  preview shows.

Other requirements:

- **PRF-1 – PRF-3**: A. The reference workflow runs three times on each reference 
  log; the median time and the peak memory are compared with the figures.
- **PRF-4, PRF-5**: T.
- **PRF-6, PRF-7**: A. The response times of the web interface are measured during 
  a scripted session, once alone and once with 10 simulated users.
- **USE-1**: D. A usability test with at least three people without process mining 
  knowledge records the time that each takes and the help that each needs.
- **USE-2**: D. **USE-3, USE-4**: I, of the list of error messages and of the texts 
  of the web interface.
- **IF-1, IF-2**: D, in Firefox and in a Chromium-based browser. 
  **IF-3, IF-6, IF-8, IF-9**: T. **IF-4**: I, and D within SC-9. **IF-5**: T, by 
  validating the description against [OPENAPI]. **IF-7**: I.
- **DB-1 – DB-5**: T. **DB-6**: T, by restoring a copy of the data location into a 
  second installation.
- **DC-1 – DC-4**: I.
- **QA-1**: T, by stopping the process of the system while it saves, and checking 
  the data after a restart. **QA-2**: I and T. **QA-3**: D. **QA-4**: T. **QA-5**: 
  T, by a check of the dependencies of each module. **QA-6**: T, by a build that 
  fails on public items without documentation.

## 5. Appendices

### 5.1 Assumptions and dependencies

- Event data arrives as event logs: XES files, or CSV files with one event per row. 
  Preparing event logs from raw data happens outside the system.
- XES files follow [XES]; CSV files follow [CSV] and have a header row; PNML files 
  follow [PNML].
- Users have a current version of a widely used web browser.
- The computer the system runs on has Linux.
- Publicly available real-life event logs, such as those of the BPI Challenge, are 
  available for verification.

### 5.2 Acronyms and abbreviations

| Acronym | Meaning                                             |
| :------ | :-------------------------------------------------- |
| API     | application programming interface                   |
| BPI     | business process intelligence                       |
| CSV     | comma-separated values                              |
| HTTP    | Hypertext Transfer Protocol                         |
| IEC     | International Electrotechnical Commission           |
| IEEE    | Institute of Electrical and Electronics Engineers   |
| IETF    | Internet Engineering Task Force                     |
| JSON    | JavaScript Object Notation                          |
| ISO     | International Organization for Standardization      |
| PNG     | Portable Network Graphics                           |
| PNML    | Petri Net Markup Language                           |
| RFC     | Request for Comments, a document series of the IETF |
| SQL     | Structured Query Language                           |
| SRS     | software requirements specification                 |
| SVG     | Scalable Vector Graphics                            |
| TBD     | to be determined                                    |
| TLS     | Transport Layer Security                            |
| UTC     | Coordinated Universal Time                          |
| UTF     | Unicode Transformation Format                       |
| W3C     | World Wide Web Consortium                           |
| XES     | eXtensible Event Stream                             |

### 5.3 Traceability

Each requirement names the items of the vision that it serves (section 3). The list 
below gives the other direction: for each item of the vision, the requirements that 
serve it. The group of a requirement names the part of the system that it belongs 
to: the platform, the module contract, the data kinds or a module (1.4); this 
apportions the requirements to the parts of the system [29148].

- **G-1**: WF-14, WF-15, RUN-2, RES-11, USE-1, USE-2.
- **G-2**: WF-9.
- **G-3**: QA-5.
- **U-1**: ACC-1 – ACC-6, PRF-6, PRF-7, USE-3, USE-4, IF-1, DB-5, QA-2 – QA-4.
- **U-2**: WF-14, ACC-1 – ACC-4, ACC-6, ACC-7, PRF-6, PRF-7, USE-1 – USE-4, IF-1, 
  DB-5, QA-2 – QA-4.
- **CAP-1**: DATA-1 – DATA-3, M-XES-1 – M-XES-7.
- **CAP-2**: DATA-1 – DATA-3, M-CSV-1 – M-CSV-5, M-CSV-8 – M-CSV-14.
- **CAP-3**: FS-1 – FS-3, FS-6 – FS-10, FS-12 – FS-14, DATA-12, PRF-4, DB-1, DB-2.
- **CAP-4**: DATA-5, DATA-8 – DATA-10, M-ALPHA-1, M-ALPHA-3.
- **CAP-5**: DATA-5, DATA-7 – DATA-10, M-REPLAY-1 – M-REPLAY-6, M-REPLAY-11, 
  M-REPLAY-12, M-NETVIEW-4.
- **CAP-6**: DATA-6, DATA-8 – DATA-10, M-REPLAY-1, M-REPLAY-7 – M-REPLAY-9, 
  M-REPLAY-11, M-NETVIEW-3, M-NETVIEW-6, M-PREVIEW-8.
- **CAP-7**: DATA-7 – DATA-10, M-STAT-1 – M-STAT-5.
- **CAP-8**: WF-1 – WF-11, WF-13, WF-15 – WF-23, STEP-1, STEP-2, IF-2, DB-1.
- **CAP-9**: FS-16, RUN-1 – RUN-9, STEP-6, STEP-8, PRF-5.
- **CAP-10**: RUN-10, RES-1, RES-2, RES-10, RES-11, M-PREVIEW-3, M-PREVIEW-4, DB-1, 
  DB-4, QA-1.
- **CAP-11**: FS-4, RUN-11, RES-3 – RES-5, STEP-6, STEP-7, DB-1 – DB-4.
- **CAP-12**: FS-11, RES-6, RES-7.
- **CAP-13**: RES-8, RES-9, STEP-12, DATA-7, M-CSV-15, M-CSV-16, M-PNML-7, 
  M-PNML-8, M-REPLAY-10.
- **CAP-14**: IF-3 – IF-8.
- **CAP-17**: DATA-5, M-PNML-1 – M-PNML-6, M-PNML-8.
- **CAP-19**: RES-2, STEP-13, STEP-14, DATA-11, M-REPLAY-12, M-NETVIEW-1 – 
  M-NETVIEW-4, M-NETVIEW-6, M-PREVIEW-1, M-PREVIEW-2, M-PREVIEW-5 – M-PREVIEW-8.
- **QG-1**: FS-4, FS-5, RUN-5, RES-3, RES-7, STEP-3, STEP-4, STEP-14, DATA-3.
- **QG-2**: PRF-1 – PRF-3.
- **QG-3**: STEP-5, STEP-10, STEP-11, M-ALPHA-2, QA-6.
- **QG-4**: STEP-1, STEP-12, STEP-13, QA-5.
- **C-1**: DC-3.
- **C-2**: DC-1, DC-2.
- **C-3**: M-XES-1.
- **SC-1**: DATA-4, IF-2.
- **SC-2**: RUN-3, STEP-9, DATA-12, M-CSV-6, M-CSV-7, USE-1.
- **SC-3**: RUN-8, RUN-9, STEP-8, PRF-5.
- **SC-4**: RES-1, RES-4, QA-1.
- **SC-5**: WF-11, RES-5, RES-6.
- **SC-6**: RES-6.
- **SC-7**: FS-10, FS-11, FS-14, FS-15, DB-3.
- **SC-8**: RES-8, RES-9, M-CSV-15, M-PNML-7.
- **SC-9**: IF-3, IF-4.
- **SC-10**: STEP-10, STEP-11, M-ALPHA-2.
- **SC-11**: QA-5.
- **SC-12**: PRF-1, PRF-2.
- **SC-13**: WF-10, WF-23, RUN-5.
- **SC-14**: M-PNML-2, M-REPLAY-6.
- **SC-15**: M-NETVIEW-4, M-PREVIEW-1, M-PREVIEW-6.
- **SC-16**: WF-21 – WF-23.
- **R-1**: PRF-2 – PRF-4.
- **R-3**: DC-1.
- **R-5**: M-CSV-7.
- **Operators**: IF-9, DB-6.
- **Product statement**: DC-4.

No requirement of the first release serves CAP-15, CAP-16 and CAP-18, which belong 
to later releases. The risks R-2 and R-4 concern the project rather than the 
system; the priorities of the requirements (1.4) answer R-4.

### 5.4 Items to be determined

- **TBD-1.** The default retention period of removed files (FS-13). Proposed: 30 
  days.
- **TBD-2.** The forms in which PNML files made by other tools state the final 
  marking and silent transitions, which [PNML] does not define, and which of them 
  the system reads (M-PNML-3, M-PNML-5, M-PNML-7). Proposed: the forms that ProM 
  and PM4Py write.
- **TBD-3.** Whether M-REPLAY uses Petri nets with silent transitions or with 
  several transitions that stand for one activity (M-REPLAY-11). Proposed: it does 
  not; a later module, with another technique, uses them.
