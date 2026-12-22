# Vision

- Status: draft, 2026-11-30.

## Product statement

The product is named Stezhka ([name.md](name.md)).

Stezhka lets process mining experts turn their work into workflows that business 
analysts without process mining knowledge run again and again to obtain results for 
their decisions. It is open source and aimed at small organisations and research 
groups.

## Problem

Process mining reveals how processes actually run, from the events that information 
systems record. Each of its steps calls for specialist knowledge: bringing the data 
in, choosing and configuring the techniques, reading the results. The business 
analysts who need the results to make decisions rarely have that knowledge. A 
result that an expert has worked out once is hard to hand over to them, and the 
work has to be done again whenever new data arrive.

## Terms

- **Event log**: the recorded events of a process. Each event belongs to one 
  *case*, a single run of the process such as one order; it names an *activity*, 
  such as "Pay", and has a time or a position within its case.
- **Event data**: recorded events in any form, such as rows of a table or the 
  result of a database query. An event log is event data organised by case.
- **XES**: the IEEE standard format for exchanging event logs.
- **Process model**: a description of the orders in which the activities of a 
  process may happen.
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

## Goals

- **G-1.** A business analyst without process mining knowledge obtains results 
  about a process by running a template that an expert has prepared.
- **G-2.** Experts capture their work as templates instead of repeating it for each 
  new question or each new batch of data.
- **G-3.** Third parties extend the system with modules of their own.

## Users

- **U-1. Process mining expert.** Knows process mining, and typically SQL and 
  Python. Answers one-off questions about processes, uploads event data into the 
  system, builds workflows that are to be run again, and publishes them as 
  templates.
- **U-2. Business analyst.** Knows the business, its processes and its data, and 
  works with reports and statistics, but does not know process mining techniques. 
  Runs templates, gives them their inputs and settings, and uses the results to 
  make decisions. Does not build workflows.

Other stakeholders:

- **Operators** install and run the system.
- **Integrators** connect other systems to the system through its API.
- **Extension developers** add modules of their own, from the release that offers 
  CAP-16.

## User environment

- The system is installed either on one person's own computer, for that person 
  alone, or on a server shared by a team. On a shared server, each user has an 
  account and a file storage of their own. The files, workflows, runs and results 
  of a user are available to that user alone; the templates that experts publish 
  are available to the other members of the team.
- The system analyses historical event data: events already recorded, not cases 
  that are still running.

## Capabilities

The platform offers its capabilities for the analysis steps of any module. The 
capabilities of modules come from modules: one capability may come from several 
modules, and one module may offer several capabilities.

Platform:

- **CAP-3.** Upload files into a file storage of one's own, remove them, and 
  restore files removed recently.
- **CAP-8.** Build workflows from analysis steps and groups of them, and publish 
  workflows as templates that others run or use as analysis steps.
- **CAP-9.** Run workflows and templates on request, follow the progress of a run, 
  and cancel it.
- **CAP-10.** Keep the results of runs and open them again later.
- **CAP-11.** Keep a history of runs that shows what each run used and how it ended.
- **CAP-12.** Repeat a run from the history exactly as it was configured.
- **CAP-13.** Export results to files.
- **CAP-14.** Let other systems use the capabilities of the system through a 
  documented API.
- **CAP-16.** Add modules from third parties.

Import modules:

- **CAP-1.** Import event logs in the standard exchange format for event logs.
- **CAP-2.** Turn event data from tables with one event per row into event logs.
- **CAP-17.** Import process models made in other systems.
- **CAP-18.** Turn event data from databases into event logs.

Analysis modules:

- **CAP-4.** Discover a process model from an event log.
- **CAP-5.** Check how an event log conforms to a process model, and see where the 
  two differ.
- **CAP-6.** Enhance a process model with information from an event log.
- **CAP-7.** See basic statistics of an event log.
- **CAP-15.** Restrict a run to part of an event log.

Presentation modules:

- **CAP-19.** Present results as diagrams and tables, such as a process model drawn 
  with the deviations of an event log highlighted on it.

## Releases

The first release offers CAP-1 to CAP-14, CAP-17 and CAP-19, with one analysis 
technique each for discovery, conformance checking and enhancement. Its API offers 
the same capabilities as its user interface, except showing results and saving them 
as images, which belong to the interface; the API gives the data that showing a 
result needs.

Later releases add CAP-15, CAP-16, CAP-18 and access control for other systems that 
use the API.

Not part of the first release:

- monitoring of running cases;
- prediction, simulation, recommendations and other advanced analytics;
- generative AI;
- automated execution of actions in source systems;
- task mining;
- preparation of event logs from raw data: joining tables, correlating records, 
  cleaning data.

## Quality goals

- **QG-1. Reproducibility.** Every result can be traced to the event data and the 
  configuration it was computed from. Repeating a run on the same event data, with 
  the same configuration and the same versions of the modules, gives the same 
  result.
- **QG-2. Performance.** The size of the event logs the system can analyse and the 
  time a run takes are primary qualities.
- **QG-3. Correctness.** Each analysis technique behaves as its documentation 
  states, including its documented limitations.
- **QG-4. Extensibility.** A new module is added to the system without changes to 
  the existing modules.

## Constraints

- **C-1.** The first release is developed as a bachelor's qualification thesis in 
  software engineering. It is complete and working by the defence, in spring or 
  early summer 2027, and meets the university's requirements for the thesis.
- **C-2.** One developer builds the system.
- **C-3.** XES support follows IEEE 1849-2016; the later revision of the standard 
  is not available.

## Success criteria for the first release

- **SC-1.** An expert, using only the user interface of the system, uploads a 
  publicly available real-life event log into the file storage, and builds a 
  workflow that imports it and produces four results: a discovered process model, a 
  conformance report, an enhanced process model and statistics. The expert 
  publishes the workflow as a template. This holds both for the log in the standard 
  exchange format and for the same log as a table, and both give the same results.
- **SC-2.** A business analyst without process mining knowledge uploads a file of 
  the same structure into their own file storage, runs that template with the file 
  as its input, and obtains the four results of SC-1, without changing the workflow.
- **SC-3.** A run of that template shows its progress and can be cancelled.
- **SC-4.** After the system has been restarted, the results of earlier runs open 
  again, and the history shows runs, with what each used and how it ended.
- **SC-5.** The expert changes the workflow and publishes it again after a run. The 
  configuration of the earlier run still opens, and repeating that run from the 
  history, with unchanged modules, gives the same results as before.
- **SC-6.** The analyst uploads event data of a later period as a new file and runs 
  the template on it. Repeating the run gives the same results as before.
- **SC-7.** A removed file can be restored, after which the runs that read it can 
  be repeated. Once a removed file is gone for good, the runs that read it cannot 
  be repeated.
- **SC-8.** Every result of a run can be exported to a file.
- **SC-9.** Another program, working only from the API documentation, uploads a 
  file, runs the template on it and obtains its results through the API.
- **SC-10.** Each analysis technique gives the documented results on event logs 
  whose correct results are known.
- **SC-11.** A new module with another analysis technique for one of the families 
  is added without changes to the existing modules.
- **SC-12.** The workflow of SC-1 completes within the target time for event logs 
  of the target sizes.
- **SC-13.** While the expert keeps working on the workflow of a published 
  template, a business analyst's run of the template uses the template as it was 
  last published.
- **SC-14.** An expert publishes a template that checks how an event log conforms 
  to a process model, both given as inputs. A business analyst has a process model 
  of how the process should run, made in another system. The analyst uploads it and 
  an event log into their own file storage, runs the template with them, and 
  obtains a report of where the two differ. A process model that the system cannot 
  use is rejected with a message that says why.
- **SC-15.** The business analyst of SC-14 sees the process model as a diagram on 
  which the deviations of the event log are highlighted, and saves the diagram as 
  an image.
- **SC-16.** An expert builds a workflow that holds the template of SC-14 as one of 
  its steps, and publishes it as a template. When the template of SC-14 is 
  published again, the workflow uses its new content, while the template published 
  from the workflow stays as it was.

## Risks

- **R-1.** Large event logs demand much memory, storage and time.
- **R-2.** The XES standard in use is not its latest revision.
- **R-3.** The time until the defence is limited, and the developer is new to the 
  implementation language.
- **R-4.** The scope grows beyond what one developer can complete.
- **R-5.** Structural changes in the sources of event data, decided by the 
  business, make templates fail or make their results incomparable.

## Open issues

- **OI-2.** Connectors to external data sources and to destinations of results.
- **OI-5.** Object-centric event data, in which one event concerns several objects, 
  such as an order and its deliveries.

## Sources

- IEEE Task Force on Process Mining, *Process Mining Manifesto*, 2011. Its 
  challenges "Improving Usability for Non-Experts" and "Improving Understandability 
  for Non-Experts" are the problem this system addresses (Problem, G-1, U-2).
- W. M. P. van der Aalst, *Process Mining: Data Science in Action*, 2nd ed., 
  Springer, 2016. Discovery, conformance checking and enhancement as the three 
  types of process mining (CAP-4 to CAP-6); one-off, repeated and routine use of 
  process mining, which separates U-1 from U-2 (Sect. 11.2).
- T. Srivastava, M. Kerremans, D. Sugden, 
  *Magic Quadrant for Process Mining Platforms*, Gartner, 15 April 2025, G00816659. 
  The mandatory features of process mining platforms (event log extraction, process 
  discovery with basic statistics, conformance, enhancement) define the scope of 
  the first release (CAP-1 to CAP-7) and of CAP-18; its common features are the 
  list of what the first release leaves out.
