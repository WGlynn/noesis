"""Attack on Will's ruling of 2027-01-02: someone who vouches for a fake loses HALF OF WHAT THEY PUT BEHIND THAT VOUCH. Exact arithmetic, toy model.
Model: a fake that isn't caught brings the cheater 1. The voucher puts up n per fake. Caught with chance q, a share s of what was put up is lost.
"""
q_star=lambda n,s:1/(1+s*n)
print('1. fakes stop paying once more than this share is caught')
for n in (1,3,9,18): print('   put up %2d:  lose all %4.1f%%   lose half %4.1f%%'%(n,100*q_star(n,1),100*q_star(n,.5)))
print('   only the amount lost matters: half of 18 is the same protection as all of 9')
print('\n2. how much has to be put up per 1 gained, if this share is caught')
# catch rates of the best link check we tested (docs/DESIGN-unscored-until-used.md, noesis 33d7846a): ring kind, careless vouches, share caught
for name,q in (('quiet ring, 1 careless vouch',.73),('copying ring, 1',.21),('quiet ring, 10',.11),('copying ring, 10',.05)):
    print('   %-29s %3.0f%% caught:  lose all %5.1f   lose half %5.1f   | 9 put up, half lost: %s'%(name,100*q,(1-q)/q,2*(1-q)/q,'holds' if q>q_star(9,.5) else 'FAKES PAY'))
print('\n3. ATTACK, one pile behind many vouches: the same 9 stands behind k fakes at once, each catch takes half of what is left')
for q in (.21,.5,.9):
    print('   %2.0f%% caught: '%(100*q),'  '.join('k=%-3d %+7.1f'%(k,k*(1-q)-9*(1-(1-q/2)**k)) for k in (1,5,20,100)),'  | a separate 9 for each: %+.1f per fake'%((1-q)-4.5*q))
print('\n4. a person with 100 standing who is tricked m times, 9 put up each time: what they have left')
for m in (1,2,5): print('   m=%d  half of that vouch %5.1f   all of that vouch %5.1f   half of everything %5.1f'%(m,100-4.5*m,100-9*m,100*.5**m))
print('\n5. a cheater with 90 standing: caught fakes until fewer than 9 are left to put up')
for s in (1,.5):
    S=90.;c=0
    while S>=9: S-=9*s;c+=1
    print('   lose %-4s %d'%('all' if s==1 else 'half',c))
print('\n6. an honest voucher who gets nothing for being right: average loss per vouch if this share of honest newcomers is flagged by mistake')
for f in (.023,.11): print('   %4.1f%% flagged:  lose all %.2f   lose half %.2f'%(100*f,9*f,4.5*f))
