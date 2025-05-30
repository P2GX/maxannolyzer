import { ComponentFixture, TestBed } from '@angular/core/testing';

import { QcviewComponent } from './qcview.component';

describe('QcviewComponent', () => {
  let component: QcviewComponent;
  let fixture: ComponentFixture<QcviewComponent>;

  beforeEach(async () => {
    await TestBed.configureTestingModule({
      imports: [HomeComponent]
    })
    .compileComponents();
    
    fixture = TestBed.createComponent(HomeComponent);
    component = fixture.componentInstance;
    fixture.detectChanges();
  });

  it('should create', () => {
    expect(component).toBeTruthy();
  });
});
