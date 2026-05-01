export type MaxoRelation = 'observable' | 'prenatallyObservable';

export interface MaxoAnnotation {
  hpoId: string;
  hpoLabel: string;
  relation: MaxoRelation;
  maxoId: string;
  maxoLabel: string;
  creatorId: string;
}