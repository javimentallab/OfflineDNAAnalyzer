p='out_ui_07.txt'
s=open(p,encoding='utf8').read()
s=s.replace('ahol a Sprime archaikus alléljait talált','ahol a Sprime archaikus allélokat talált')
old='két ember, 1,8 %-kal és 2,1 %-kal, valójában nem különbözik."'
assert 'Két ember, 1,8 %-kal és 2,1 %-kal, valójában nem különbözik."' in s
s=s.replace('Két ember, 1,8 %-kal és 2,1 %-kal, valójában nem különbözik."','Két ember, 1,8 %-kal és 2,1 %-kal, valójában nem különbözik.\n\nAz Ön konkrét archaikus szakaszai sorsjáték: mindannyian más-más darabokat hordozunk, és együtt a mai emberek még mindig a neandervölgyi genom körülbelül 40 %-át őrzik."')
open(p,'w',encoding='utf8').write(s)
