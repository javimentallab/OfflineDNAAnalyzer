import sys; sys.path.insert(0,'.')
from pat import pat
for k in ['RHO-related retinopathy','RP2-related retinopathy','PURA-related neurodevelopmental disorder','PTBP2-related neurodevelopmental disease','PLN-related cardiomyopathy','RYR1-related myopathy','RRM2B-related mitochondrial disease','Retinitis pigmentosa 99']:print(k,'|',pat(k))
