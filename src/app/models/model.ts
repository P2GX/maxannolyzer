export type MaxoRelation = 'observable' | 'prenatallyObservable';

export interface MaxoAnnotation {
  hpoId: string;
  hpoLabel: string;
  relation: MaxoRelation;
  maxoId: string;
  maxoLabel: string;
  creatorId: string;
}
/** How many HPO terms are annotated to a diagnostic MAxO term */
export interface MaxoCoverage {
  id: string;
  label: string;
  direct: number;
  withSubterms: number;
}

/** Definition of a diagnostic term and the terms directly above and below it */
export interface MaxoContext {
  definition: string | null;
  synonyms: string[];
  parents: MaxoCoverage[];
  children: MaxoCoverage[];
}

export type QueueKind = 'medicalAction' | 'notDiagnostic' | 'specialistOnly';

/** An HPO term whose annotations should be looked at again */
export interface ReviewItem {
  hpoId: string;
  hpoLabel: string;
  definition: string | null;
  flagged: MaxoAnnotation[];
  others: MaxoAnnotation[];
}

export interface ReviewQueue {
  nMedicalAction: number;
  nNotDiagnostic: number;
  nSpecialistOnly: number;
  items: ReviewItem[];
}
