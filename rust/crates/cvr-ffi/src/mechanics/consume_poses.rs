// Measured in the reference palm. Signed axes encode normal, finger direction
// and thumb side as 1, 2 and 3. Mirroring the remaining axis preserves handedness.
// Each row has the local rotations of the thumb through little finger, three
// joints per digit, in signed 16-bit quaternion order XYZW.
struct HandFit {
    centre: V3,
    offset: V3,
    axes: [i8; 3],
    mirror: usize,
    joints: [[i16; 4]; 15],
}
impl HandFit {
    fn place(&self, palm: &con::Palm, side: usize, take: &mut con::Take) -> Option<(V3,Q)> {
        let basis = [palm.n,palm.d,palm.t];
        let axis = |j: usize| {
            let a=self.axes[j];
            let sign=if side==0 && self.mirror==j {-1.}else{1.};
            mul(basis[a.unsigned_abs() as usize-1], f64::from(a.signum()) * sign)
        };
        let q=con::turn(0,axis(0),1,axis(1))?;
        let pos=(0..3).fold(palm.skin, |v,j|add(v,mul(basis[j],self.offset[j])));
        take.centre=self.centre;
        take.p=pos;
        take.q=q;
        Some((pos,q))
    }
}
fn pose_number(model:&Model)->u16 {
    match (model.mesh,model.look) {
        (r"base\items\quest\q003__drug_inhaler\q003__drug_inhaler_02.mesh", _) => 1,
        (r"base\items\interactive\medical\int_medical_002__syringe\int_medical_002__syringe_handle.mesh", _) => 2,
        (r"betapatch\vr_cellar\pic_hot_roddys_road_ready_coffee.mesh", _) => 59,
        (r"betapatch\vr_cellar\pic_pepper_chips.mesh", _) => 60,
        (r"betapatch\vr_cellar\pic_creatine_log.mesh", _) => 61,
        (r"betapatch\vr_cellar\pic_dolphin_jerky.mesh", _) => 62,
        (r"betapatch\vr_cellar\pic_donaghys.mesh", _) => 63,
        (r"betapatch\vr_cellar\pic_alcohol_centzon_totochtin.mesh", _) => 64,
        (r"betapatch\vr_cellar\pic_alcohol_randver.mesh", _) => 65,
        (r"betapatch\vr_cellar\pic_alcohol_absynth.mesh", _) => 66,
        (r"betapatch\vr_cellar\pic_champaradise.mesh", _) => 67,
        (r"betapatch\vr_cellar\pic_chateu_piquette.mesh", _) => 68,
        (r"betapatch\vr_cellar\pic_sain_ruisseau.mesh", _) => 69,
        (r"betapatch\vr_cellar\pic_beverage_water.mesh", _) => 70,
        (r"betapatch\vr_cellar\pic_beverage_tomato_juice.mesh", _) => 71,
        (r"betapatch\vr_cellar\pic_beverage_chromanticore_lime.mesh", _) => 72,
        (r"betapatch\vr_cellar\pic_beverages_vitamine.mesh", _) => 73,
        (r"betapatch\vr_cellar\pic_beverage_chromanticore_fizz.mesh", _) => 74,
        (r"betapatch\vr_cellar\pic_beverage_tea_te_matcha.mesh", _) => 75,
        (r"betapatch\vr_cellar\pic_beverage_tea_te_sencha.mesh", _) => 76,
        (r"betapatch\vr_cellar\pic_beverage_tea_te_oolong.mesh", _) => 77,
        (r"betapatch\vr_cellar\pic_vatnajokull_still.mesh", _) => 78,
        (r"betapatch\vr_cellar\pic_vatnajokull_sparkling.mesh", _) => 79,
        (r"betapatch\vr_cellar\pic_food_fresh_fruits.mesh", _) => 80,
        (r"betapatch\vr_cellar\pic_pizza_locust.mesh", _) => 81,
        (r"betapatch\vr_cellar\pic_pizza_artichoke.mesh", _) => 82,
        (r"betapatch\vr_cellar\pic_pizza_pinapple.mesh", _) => 83,
        (r"betapatch\vr_cellar\pic_tamales.mesh", _) => 84,
        (r"betapatch\vr_cellar\chef_tajine.mesh", _) => 85,
        (r"betapatch\vr_cellar\pic_food_dark_choco.mesh", _) => 86,
        (r"betapatch\vr_cellar\pic_food_milk_choco.mesh", _) => 87,
        (r"betapatch\vr_cellar\pic_norimaki.mesh", _) => 88,
        (r"betapatch\vr_cellar\pic_nigiri.mesh", _) => 89,
        (r"betapatch\vr_cellar\pic_food_pierres_croissant.mesh", _) => 90,
        (r"betapatch\vr_cellar\pic_food_got_escargot.mesh", _) => 91,
        (r"betapatch\vr_cellar\pic_food_bellpeppers_and_beef.mesh", _) => 92,
        (r"betapatch\vr_cellar\chef_hawt_93.mesh", _) => 93,
        (r"betapatch\vr_cellar\chef_hawt_94.mesh", _) => 94,
        (r"betapatch\vr_cellar\chef_hawt_95.mesh", _) => 95,
        (r"betapatch\vr_cellar\chef_hawt_96.mesh", _) => 96,
        (r"betapatch\vr_cellar\pic_comrade_kolyas_premium_black_caviar.mesh", _) => 97,
        (r"betapatch\vr_cellar\pic_mre.mesh", _) => 98,
        (r"betapatch\vr_cellar\pic_hefty_chef_fettuccine_alfred_xxl.mesh", _) => 99,
        (r"betapatch\vr_cellar\pic_mq_055_chromanticore_special.mesh", _) => 100,
        (r"betapatch\vr_cellar\pic_mq_055_pizza.mesh", _) => 101,
        (r"betapatch\vr_cellar\pic_mq_055_centzon_tequila.mesh", _) => 102,
        (r"betapatch\vr_cellar\pic_alcohol_abydos_classic.mesh", _) => 103,
        (r"betapatch\vr_cellar\pic_alcohol_abydos_kingsize.mesh", _) => 104,
        (r"betapatch\vr_cellar\pic_alcohol_broseph_ale.mesh", _) => 105,
        (r"betapatch\vr_cellar\pic_alcohol_broseph_lager.mesh", _) => 106,
        (r"betapatch\vr_cellar\pic_alcohol_21st_stout.mesh", _) => 107,
        (r"betapatch\vr_cellar\pic_bumelant.mesh", _) => 108,
        (r"betapatch\vr_cellar\pic_alcohol_moonshine.mesh", _) => 109,
        (r"betapatch\vr_cellar\pic_alcohol_trailerbrew.mesh", _) => 110,
        (r"betapatch\vr_cellar\drink_bottle_p_especial.mesh", _) => 111,
        (r"betapatch\vr_cellar\pic_beverage_coffee_matapang.mesh", _) => 112,
        (r"betapatch\vr_cellar\pic_nicola.mesh", _) => 113,
        (r"betapatch\vr_cellar\pic_beverage_coffee_matapang_black.mesh", _) => 114,
        (r"betapatch\vr_cellar\pic_beverage_coffee_milk.mesh", _) => 115,
        (r"betapatch\vr_cellar\pic_beverage_coffee_milk_sugar.mesh", _) => 116,
        (r"betapatch\vr_cellar\pic_beverage_coffee_matapang_decaf.mesh", _) => 117,
        (r"betapatch\vr_cellar\pic_dairing_dairy.mesh", _) => 118,
        (r"betapatch\vr_cellar\pic_spunky_monkey.mesh", _) => 119,
        (r"betapatch\vr_cellar\pic_spunky_monkey_mint.mesh", _) => 120,
        (r"betapatch\vr_cellar\pic_cirrus_classic.mesh", _) => 121,
        (r"betapatch\vr_cellar\pic_cirrus_lime.mesh", _) => 122,
        (r"betapatch\vr_cellar\pic_cirrus_light.mesh", _) => 123,
        (r"betapatch\vr_cellar\pic_nicola_blue.mesh", _) => 124,
        (r"betapatch\vr_cellar\pic_food_eezybeef.mesh", _) => 125,
        (r"betapatch\vr_cellar\pic_food_wonton.mesh", _) => 126,
        (r"betapatch\vr_cellar\pic_raw_meat.mesh", _) => 127,
        (r"betapatch\vr_cellar\pic_holobites_grape_pie.mesh", _) => 128,
        (r"betapatch\vr_cellar\pic_holobites_mint_pie.mesh", _) => 129,
        (r"betapatch\vr_cellar\pic_holobites_peach_pie.mesh", _) => 130,
        (r"betapatch\vr_cellar\pic_orgiatic_salsa_agave.mesh", _) => 131,
        (r"betapatch\vr_cellar\pic_orgiatic_vinegar_chilli.mesh", _) => 132,
        (r"betapatch\vr_cellar\pic_moonchies_andromeda.mesh", _) => 133,
        (r"betapatch\vr_cellar\pic_moonchies_pulsar.mesh", _) => 134,
        (r"betapatch\vr_cellar\pic_moonchies_sour_planet.mesh", _) => 135,
        (r"betapatch\vr_cellar\pic_leelou_beans_lagoon.mesh", _) => 136,
        (r"betapatch\vr_cellar\pic_leelou_beans_meyer_lemon.mesh", _) => 137,
        (r"betapatch\vr_cellar\pic_leelou_beans_platain.mesh", _) => 138,
        (r"betapatch\vr_cellar\pic_leelou_beans_tropical.mesh", _) => 139,
        (r"betapatch\vr_cellar\pic_sojasil_eruption.mesh", _) => 140,
        (r"betapatch\vr_cellar\pic_sojasil_molotov_cocktail.mesh", _) => 141,
        (r"betapatch\vr_cellar\pic_sojasil_nitroglycerin.mesh", _) => 142,
        (r"betapatch\vr_cellar\pic_sojasil_radioactive.mesh", _) => 143,
        (r"betapatch\vr_cellar\pic_sojasil_second_impact.mesh", _) => 144,
        (r"betapatch\vr_cellar\chef_hawt_145.mesh", _) => 145,
        (r"betapatch\vr_cellar\pic_moonchies_original.mesh", _) => 146,
        (r"betapatch\vr_cellar\pic_mr_whitey.mesh", _) => 147,
        (r"betapatch\vr_cellar\pic_orgiatic.mesh", _) => 148,
        (r"betapatch\vr_cellar\pic_popturd.mesh", _) => 149,
        (r"betapatch\vr_cellar\pic_soiasil_dynamite.mesh", _) => 150,
        (r"betapatch\vr_cellar\pic_alcohol_ze_teixeira.mesh", _) => 151,
        (r"betapatch\vr_cellar\pic_odickin.mesh", _) => 152,
        (r"betapatch\vr_cellar\pic_bolshevik.mesh", _) => 153,
        (r"betapatch\vr_cellar\pic_alcohol_conine.mesh", _) => 154,
        (r"betapatch\vr_cellar\pic_joe_tiels.mesh", _) => 155,
        (r"betapatch\vr_cellar\pic_alcohol_papa_garcin.mesh", _) => 156,
        (r"betapatch\vr_cellar\pic_alcohol_blue_grass.mesh", _) => 157,
        (r"betapatch\vr_cellar\pic_nicola_fire.mesh", _) => 158,
        (r"betapatch\vr_cellar\pic_beverage_soulhiker.mesh", _) => 159,
        (r"betapatch\vr_cellar\pic_beverages_oolong.mesh", _) => 160,
        (r"betapatch\vr_cellar\pic_tiancha_pomegranate.mesh", _) => 161,
        (r"betapatch\vr_cellar\pic_tiancha_berry.mesh", _) => 162,
        (r"betapatch\vr_cellar\pic_soop.mesh", _) => 163,
        (r"betapatch\vr_cellar\pic_nicola_red.mesh", _) => 164,
        (r"betapatch\vr_cellar\pic_beverage_realwater_still.mesh", _) => 165,
        (r"betapatch\vr_cellar\pic_beverage_realwater_sparkling.mesh", _) => 166,
        (r"betapatch\vr_cellar\pic_beverages_naranjita_classic.mesh", _) => 167,
        (r"betapatch\vr_cellar\pic_beverages_naranjita_zero.mesh", _) => 168,
        (r"betapatch\vr_cellar\pic_chromanticore.mesh", _) => 169,
        (r"betapatch\vr_cellar\pic_tiancha_kumquat.mesh", _) => 170,
        (r"betapatch\vr_cellar\pic_tiancha_mango.mesh", _) => 171,
        (r"betapatch\vr_cellar\pic_food_synthsnack.mesh", _) => 172,
        (r"betapatch\vr_cellar\pic_jambalaya.mesh", _) => 173,
        (r"betapatch\vr_cellar\pic_food_mrwhitey_adam.mesh", _) => 174,
        (r"betapatch\vr_cellar\pic_burrito_xxl_gold.mesh", _) => 175,
        (r"betapatch\vr_cellar\pic_burritoxxxturquesa.mesh", _) => 176,
        (r"betapatch\vr_cellar\pic_food_mrwhitey_mint.mesh", _) => 177,
        (r"betapatch\vr_cellar\pic_mr_whitey_spice.mesh", _) => 178,
        (r"betapatch\vr_cellar\pic_taco.mesh", _) => 179,
        (r"betapatch\vr_cellar\pic_shwabshwab_grape.mesh", _) => 180,
        (r"betapatch\vr_cellar\pic_shwabshwab_ketchup.mesh", _) => 181,
        (r"betapatch\vr_cellar\pic_shwabshwab_blue.mesh", _) => 182,
        (r"betapatch\vr_cellar\pic_food_rammmmen.mesh", _) => 183,
        (r"betapatch\vr_cellar\pic_slaughterhouse_vegetarian.mesh", _) => 184,
        (r"betapatch\vr_cellar\pic_slaughterhouse.mesh", _) => 185,
        (r"betapatch\vr_cellar\pic_burrito.mesh", _) => 186,
        (r"betapatch\vr_cellar\pic_food_meat_delight.mesh", _) => 187,
        (r"betapatch\vr_cellar\pic_food_veggie_delight.mesh", _) => 188,
        (r"betapatch\vr_cellar\pic_food_slaughterhouse_prime.mesh", _) => 189,
        (r"betapatch\vr_cellar\pic_food_yikes_tofubar.mesh", _) => 190,
        (r"betapatch\vr_cellar\pic_food_ave_seitan.mesh", _) => 191,
        (r"betapatch\vr_cellar\pic_bzzzzzt.mesh", _) => 192,
        (r"betapatch\vr_cellar\pic_sardines.mesh", _) => 193,
        (r"betapatch\vr_cellar\pic_alcohol_chirrisco.mesh", _) => 194,
        (r"betapatch\vr_cellar\pic_alcohol_pitorro.mesh", _) => 195,
        (r"betapatch\vr_cellar\pic_beverage_purified_rainwater.mesh", _) => 196,
        (r"betapatch\vr_cellar\pic_cactus_juice.mesh", _) => 197,
        (r"betapatch\vr_cellar\pic_food_soy_paste.mesh", _) => 198,
        (r"betapatch\vr_cellar\pic_dried_meat.mesh", _) => 199,
        (r"betapatch\vr_cellar\pic_mq_055_pierog.mesh", _) => 200,
        (r"betapatch\vr_cellar\pic_prototype_pseudoembryonic_cell_builder.mesh", _) => 201,
        (r"betapatch\vr_cellar\pic_dendritic_protoplasma_supplier.mesh", _) => 202,
        (r"betapatch\vr_cellar\pic_military_grade_lactic_acid_recyclers.mesh", _) => 203,
        (r"betapatch\vr_cellar\pic_mq_055_kopi_kadal.mesh", _) => 204,
        (r"betapatch\vr_cellar\pic_mq_055_cupcake.mesh", _) => 205,
        (r"betapatch\vr_cellar\pic_mystery_bag.mesh", _) => 206,
        (r"betapatch\vr_cellar\pic_calavera_feliz.mesh", _) => 207,
        (r"betapatch\vr_cellar\pic_david_martinez_drink.mesh", _) => 208,
        (r"betapatch\vr_cellar\pic_alcohol_massy_armagnac.mesh", _) => 209,
        (r"betapatch\vr_cellar\pic_alcohol_sake_utagawa.mesh", _) => 210,
        (r"betapatch\vr_cellar\pic_alcohol_baalbek_arak.mesh", _) => 211,
        (r"betapatch\vr_cellar\pic_alcohol_romvlvs_gin.mesh", _) => 212,
        (r"betapatch\vr_cellar\pic_alcohol_paul_night.mesh", _) => 213,
        (r"betapatch\vr_cellar\pic_johnny_silverhand.mesh", _) => 214,
        (r"betapatch\vr_cellar\pic_jackie_welles.mesh", _) => 215,
        (r"betapatch\vr_cellar\pic_alcohol_chateu_delen.mesh", _) => 216,
        (r"betapatch\vr_cellar\rx_inhaler_1_royce_blacklace.mesh", _) => 217,
        (r"betapatch\vr_cellar\rx_ol_donkey.mesh", _) => 218,
        (r"betapatch\vr_cellar\rx_asskick.mesh", _) => 219,
        (r"betapatch\vr_cellar\rx_oxygen_booster.mesh", _) => 220,
        (r"betapatch\vr_cellar\rx_ram_nugs.mesh", _) => 221,
        (r"betapatch\vr_cellar\rx_stamina_tube.mesh", _) => 222,
        (r"betapatch\vr_cellar\rx_carry_capacity_booster.mesh", _) => 223,
        (r"betapatch\vr_cellar\rx_memory_booster.mesh", _) => 224,
        (r"betapatch\vr_cellar\rx_stamina_booster.mesh", _) => 225,
        (r"betapatch\vr_cellar\rx_health_booster.mesh", _) => 226,
        (r"betapatch\vr_cellar\chef_pear.mesh", _) => 301,
        (r"betapatch\vr_cellar\chef_apple.mesh", _) => 302,
        (r"betapatch\vr_cellar\chef_banana.mesh", _) => 303,
        (r"base\environment\decoration\food\drinks\drink_bottle\drink_bottle_o_rum.mesh", "fluid") => 400,
        (r"base\environment\decoration\food\drinks\takeout_cup\takeout_cup_a_small.mesh", "default") => 401,
        (r"base\environment\decoration\food\packaged_food\synthetic_snack\synthetic_snack_i.mesh", "default") => 402,
        (r"base\environment\decoration\food\packaged_food\synthetic_snack\synthetic_snack_k.mesh", "default") => 403,
        (r"base\environment\decoration\food\packaged_food\synthetic_meat_bag_small\synthetic_meat_bag_e_small_b.mesh", "default") => 404,
        (r"base\environment\decoration\containers\bottles\voodoo_glass\voodoo_glass_a_bottle_b.mesh", "glass_c") => 405,
        (r"base\environment\decoration\food\drinks\drink_bottle\drink_bottle_d_champagne.mesh", "default_filled") => 406,
        (r"base\environment\decoration\food\drinks\drink_bottle\drink_bottle_h_tequila.mesh", "fluid") => 407,
        (r"base\environment\decoration\food\drinks\drink_bottle\drink_bottle_f_champagne.mesh", "fluid") => 408,
        (r"base\environment\decoration\food\drinks\drink_bottle\drink_bottle_b_wine.mesh", "default") => 409,
        (r"base\environment\decoration\food\drinks\soda_can\soda_can_g.mesh", "default") => 410,
        (r"base\environment\decoration\food\drinks\soda_can\soda_can_f.mesh", "default") => 411,
        (r"base\environment\decoration\food\drinks\soda_can\soda_can_d.mesh", "default") => 412,
        (r"base\environment\decoration\food\drinks\soda_can\soda_can_e.mesh", "default") => 413,
        (r"base\environment\decoration\food\drinks\drink_bottle\drink_bottle_n_water.mesh", "default_fluid") => 414,
        (r"base\environment\decoration\food\street_food\mixed_street_food\mixed_street_food_c_rice_bun.mesh", "default") => 415,
        (r"base\environment\decoration\food\street_food\mixed_street_food\mixed_street_food_n_pizza_quarter.mesh", "default") => 416,
        (r"base\environment\decoration\food\street_food\mixed_street_food\mixed_street_food_k_pizza_quarter.mesh", "default") => 417,
        (r"base\environment\decoration\food\packaged_food\synthetic_food\synthetic_food_a_burrito_b.mesh", "default") => 418,
        (r"base\environment\decoration\food\street_food\tajine\tajine_a_bowl_full.mesh", "default") => 419,
        (r"base\environment\decoration\food\packaged_food\synthetic_snack\synthetic_snack_n.mesh", "default") => 420,
        (r"base\environment\decoration\food\street_food\mixed_street_food\mixed_street_food_g_sushi.mesh", "default") => 421,
        (r"base\environment\decoration\food\street_food\mixed_street_food\mixed_street_food_e_sushi.mesh", "default") => 422,
        (r"base\environment\decoration\food\packaged_food\synthetic_meat_can\synthetic_meat_can_a.mesh", "default") => 423,
        (r"base\environment\decoration\food\packaged_food\synthetic_snack\synthetic_snack_j.mesh", "default") => 424,
        (r"base\environment\decoration\food\fast_food\mixed_fast_food\mixed_fast_food_h_hotdog_whole.mesh", "default") => 425,
        (r"base\environment\decoration\food\packaged_food\synthetic_meat_bag_small\synthetic_meat_bag_b_small_a.mesh", "silver") => 426,
        (r"base\items\interactive\food\int_food_002__organic_meal_j_takeout\int_food_002__organic_meal_j_takeout.mesh", "default") => 427,
        (r"base\environment\decoration\food\drinks\drink_bottle\drink_bottle_i_beer_small_censored.mesh", "filled") => 428,
        (r"base\environment\decoration\food\drinks\drink_bottle\drink_bottle_i_beer_censored.mesh", "filled") => 429,
        (r"base\environment\decoration\food\drinks\drink_bottle\drink_bottle_j_beer.mesh", "default") => 430,
        (r"base\environment\decoration\food\drinks\drink_bottle\drink_bottle_g_vodka.mesh", "fluid") => 431,
        (r"base\environment\decoration\food\drinks\soda_can\soda_can_c.mesh", "default") => 432,
        (r"base\environment\decoration\food\drinks\soda_can\soda_can_a.mesh", "default") => 433,
        (r"base\environment\decoration\food\drinks\soda_can\soda_can_b.mesh", "default") => 434,
        (r"base\environment\decoration\food\street_food\asian_street_food\asian_street_food_e.mesh", "default") => 435,
        (r"base\environment\decoration\food\packaged_food\synthetic_meat_bag_small\synthetic_meat_bag_b_small_e.mesh", "default") => 436,
        (r"base\environment\decoration\food\packaged_food\synthetic_snack\synthetic_snack_m.mesh", "default") => 437,
        (r"base\environment\decoration\food\packaged_food\synthetic_snack\synthetic_snack_a.mesh", "default") => 438,
        (r"base\environment\decoration\food\packaged_food\synthetic_snack\synthetic_snack_g.mesh", "default") => 439,
        (r"base\environment\decoration\food\drinks\drink_bottle\drink_bottle_l_whiskey.mesh", "transparent") => 440,
        (r"base\environment\decoration\food\drinks\drink_bottle\drink_bottle_c_vodka.mesh", "default_fluid") => 441,
        (r"base\environment\decoration\food\drinks\drink_bottle\drink_bottle_m_whiskey.mesh", "fluid") => 442,
        (r"base\environment\decoration\food\street_food\tajine\tajine_a_bowl_full.mesh", "regular_soup") => 443,
        (r"base\environment\decoration\food\packaged_food\synthetic_food\synthetic_food_a_burrito_c.mesh", "default") => 444,
        (r"base\environment\decoration\food\packaged_food\synthetic_food\synthetic_food_a_burrito_a.mesh", "B") => 445,
        (r"base\environment\decoration\food\packaged_food\synthetic_food\synthetic_food_a_taco_d.mesh", "default") => 446,
        (r"base\environment\decoration\food\packaged_food\synthetic_snack\synthetic_snack_e.mesh", "default") => 447,
        (r"base\environment\decoration\food\street_food\ramen_bowl\ramen_bowl_a_full_a.mesh", "default") => 448,
        (r"base\environment\decoration\food\packaged_food\synthetic_meat_bag_small\synthetic_meat_bag_e_small_c.mesh", "default") => 449,
        (r"base\environment\decoration\food\packaged_food\synthetic_food\synthetic_food_a_burrito_a.mesh", "default") => 450,
        (r"base\environment\decoration\food\packaged_food\synthetic_meat_bag_small\synthetic_meat_bag_b_small_b.mesh", "default") => 451,
        (r"base\environment\decoration\food\packaged_food\synthetic_food\synthetic_food_a_taco_b.mesh", "default") => 452,
        (r"base\environment\decoration\food\street_food\mixed_street_food\mixed_street_food_a_cup_noodle.mesh", "default") => 453,
        (r"base\environment\decoration\food\street_food\asian_street_food\asian_street_food_b.mesh", "default") => 454,
        (r"base\environment\decoration\food\packaged_food\synthetic_meat_bag_small\synthetic_meat_bag_b_small_a.mesh", "default") => 455,
        (r"base\environment\decoration\food\packaged_food\synthetic_meat_bag_small\synthetic_meat_bag_d_small_a.mesh", "default") => 456,
        (r"base\environment\decoration\food\drinks\drink_bottle\drink_bottle_i_beer_small.mesh", "filled") => 457,
        (r"base\environment\decoration\food\fast_food\mixed_fast_food\mixed_fast_food_d_burger.mesh", "default") => 458,
        (r"betapatch\vr_food\glass_tumbler.mesh", "bourbon_3") => 611,
        (r"betapatch\vr_food\glass_tumbler.mesh", "clear_3") => 612,
        (r"betapatch\vr_food\glass_tumbler.mesh", "green_3") => 613,
        (r"betapatch\vr_food\glass_tumbler.mesh", "red_3") => 614,
        (r"betapatch\vr_food\glass_tumbler.mesh", "rum_3") => 615,
        (r"betapatch\vr_food\glass_tumbler.mesh", "tequila_3") => 616,
        (r"betapatch\vr_food\glass_tumbler.mesh", "whiskey_3") => 617,
        (r"betapatch\vr_food\glass_wine.mesh", "red_3") => 618,
        (r"betapatch\vr_food\glass_wine.mesh", "white_3") => 619,
        (r"betapatch\vr_food\glass_flute.mesh", "champagne_3") => 620,
        (r"betapatch\vr_food\glass_tall.mesh", "ale_3") => 621,
        (r"betapatch\vr_food\glass_tall.mesh", "lager_3") => 622,
        (r"betapatch\vr_food\glass_tall.mesh", "stout_3") => 623,
        (r"betapatch\vr_food\sake_cup.mesh", "sake_3") => 624,
        _ => 0,
    }
}
fn hand_fit(model:&Model, part:u64, bites:u8, side:usize, opened:bool)->Option<&'static HandFit> {
    let id=pose_number(model);
    let index=match (id,part,bites) {
        (_,3,_) if wrapped_bar(model) => 425,
        (175|176|186,1,_) => 430,
        (175|176|186,2,_) => 431,
        (175,28,_) => 118,
        (176,28,_) => 119,
        (186,28,_) => 129,
        (135|146,1,_) => 426,
        (135,2,_) => 427,
        (146,2,_) => 428,
        (135,4,_) => 78,
        (146,4,_) => 89,
        (148,3,_) => 289,
        (1,0,_) => 0,
        (2,0,_) => 1,
        (59,1,_) => 432,
        (59,0,_) => 2,
        (60,0,_) => 3,
        (60,1,_) => 247,
        (60,6,_) => 246,
        (61,0,1) => 338,
        (61,0,2) => 339,
        (61,0,_) => 4,
        (62,0,_) => 5,
        (62,1,_) => 249,
        (62,6,_) => 248,
        (63,0,_) => 6,
        (63,3,_) => 250,
        (64,0,_) => 7,
        (64,7,_) => 251,
        (65,0,_) => 8,
        (65,1,_) => 252,
        (66,0,_) => 9,
        (66,3,_) => 253,
        (67,0,_) => 10,
        (67,3,_) => 254,
        (68,0,_) => 11,
        (68,3,_) => 255,
        (69,0,_) => 12,
        (70,0,_) => 13,
        (70,1,_) => 256,
        (71,0,_) => 14,
        (71,1,_) => 257,
        (72,0,_) => 15,
        (73,0,_) => 16,
        (74,0,_) => 17,
        (75,0,_) => 18,
        (76,0,_) => 19,
        (77,0,_) => 20,
        (78,0,_) => 21,
        (78,1,_) => 258,
        (79,0,_) => 22,
        (79,1,_) => 259,
        (80,0,1) => 340,
        (80,0,2) => 341,
        (80,0,_) => 23,
        (81,0,1) => 342,
        (81,0,2) => 343,
        (81,0,_) => 24,
        (82,0,1) => 344,
        (82,0,2) => 345,
        (82,0,_) => 25,
        (83,0,1) => 346,
        (83,0,2) => 347,
        (83,0,_) => 26,
        (84,0,1) => 348,
        (84,0,2) => 349,
        (84,0,_) => 27,
        (85,0,_) => 28,
        (86,0,1) => 350,
        (86,0,2) => 351,
        (86,0,_) => 29,
        (87,0,1) => 352,
        (87,0,2) => 353,
        (87,0,_) => 30,
        (88,0,_) => 31,
        (88,6,_) => 263,
        (88,24,_) => 261,
        (88,96,_) => 265,
        (88,384,_) => 262,
        (88,1536,_) => 260,
        (88,6144,_) => 264,
        (89,0,_) => 32,
        (89,14,_) => 267,
        (89,112,_) => 266,
        (89,896,_) => 271,
        (89,7168,_) => 270,
        (89,57344,_) => 269,
        (89,458752,_) => 268,
        (90,0,1) => 354,
        (90,0,2) => 355,
        (90,0,_) => 33,
        (91,0,_) => 34,
        (92,0,_) => 35,
        (93,0,1) => 356,
        (93,0,2) => 357,
        (93,0,_) => 36,
        (94,0,1) => 358,
        (94,0,2) => 359,
        (94,0,_) => 37,
        (95,0,1) => 360,
        (95,0,2) => 361,
        (95,0,_) => 38,
        (96,0,1) => 362,
        (96,0,2) => 363,
        (96,0,_) => 39,
        (97,0,_) => 40,
        (97,3,_) => 272,
        (98,0,_) => 41,
        (99,0,_) => 42,
        (100,0,_) => 43,
        (101,0,1) => 364,
        (101,0,2) => 365,
        (101,0,_) => 44,
        (102,0,_) => 45,
        (102,3,_) => 273,
        (103,0,_) => 46,
        (103,3,_) => 274,
        (104,0,_) => 47,
        (104,3,_) => 275,
        (105,0,_) => 48,
        (105,3,_) => 276,
        (106,0,_) => 49,
        (106,3,_) => 277,
        (107,0,_) => 50,
        (107,3,_) => 278,
        (108,0,_) => 51,
        (108,1,_) => 279,
        (109,0,_) => 52,
        (109,1,_) => 280,
        (110,0,_) => 53,
        (110,96,_) => 281,
        (111,0,_) => 54,
        (111,1,_) => 282,
        (112,0,_) => 55,
        (113,0,_) => 56,
        (114,0,_) => 57,
        (115,0,_) => 58,
        (115,1,_) => 283,
        (116,0,_) => 59,
        (116,1,_) => 284,
        (117,0,_) => 60,
        (118,0,_) => 61,
        (118,1,_) => 285,
        (119,0,_) => 62,
        (120,0,_) => 63,
        (121,0,_) => 64,
        (122,0,_) => 65,
        (123,0,_) => 66,
        (124,0,_) => 67,
        (125,0,_) => 68,
        (126,0,_) => 69,
        (127,0,_) => 70,
        (128,0,_) => 71,
        (128,3,_) => 286,
        (129,0,_) => 72,
        (129,3,_) => 287,
        (130,0,_) => 73,
        (130,3,_) => 288,
        (131,0,_) => 74,
        (131,3,_) => 289,
        (132,0,_) => 75,
        (132,3,_) => 290,
        (133,0,1) => 366,
        (133,0,2) => 367,
        (133,0,_) => 76,
        (133,7,_) => 291,
        (134,0,1) => 368,
        (134,0,2) => 369,
        (134,0,_) => 77,
        (134,7,_) => 292,
        (135,0,1) => 370,
        (135,0,2) => 371,
        (135,0,_) => 78,
        (136,0,_) => 79,
        (136,1,_) => 293,
        (137,0,_) => 80,
        (137,1,_) => 294,
        (138,0,_) => 81,
        (138,1,_) => 295,
        (139,0,_) => 82,
        (139,1,_) => 296,
        (140,0,1) => 372,
        (140,0,2) => 373,
        (140,0,_) => 83,
        (141,0,1) => 374,
        (141,0,2) => 375,
        (141,0,_) => 84,
        (142,0,1) => 376,
        (142,0,2) => 377,
        (142,0,_) => 85,
        (143,0,1) => 378,
        (143,0,2) => 379,
        (143,0,_) => 86,
        (144,0,1) => 380,
        (144,0,2) => 381,
        (144,0,_) => 87,
        (145,0,1) => 382,
        (145,0,2) => 383,
        (145,0,_) => 88,
        (146,0,1) => 384,
        (146,0,2) => 385,
        (146,0,_) => 89,
        (147,0,1) => 386,
        (147,0,2) => 387,
        (147,0,_) => 90,
        (148,0,_) => 74,
        (149,0,_) => 92,
        (149,1,_) => 298,
        (149,2,_) => 297,
        (150,0,1) => 388,
        (150,0,2) => 389,
        (150,0,_) => 93,
        (151,0,_) => 94,
        (151,3,_) => 299,
        (152,0,_) => 95,
        (152,7,_) => 300,
        (153,0,_) => 96,
        (153,3,_) => 301,
        (154,0,_) => 97,
        (154,1,_) => 302,
        (155,0,_) => 98,
        (155,3,_) => 303,
        (156,0,_) => 99,
        (156,3,_) => 304,
        (157,0,_) => 100,
        (157,7,_) => 305,
        (158,0,_) => 101,
        (159,0,_) => 102,
        (160,0,_) => 103,
        (161,0,_) => 104,
        (162,0,_) => 105,
        (163,3,_) => 433,
        (163,0,_) => 106,
        (164,0,_) => 107,
        (165,0,_) => 108,
        (166,0,_) => 109,
        (167,0,_) => 110,
        (168,0,_) => 111,
        (169,0,_) => 112,
        (170,0,_) => 113,
        (171,0,_) => 114,
        (172,3,_) => 434,
        (172,0,_) => 115,
        (173,0,_) => 116,
        (174,0,1) => 390,
        (174,0,2) => 391,
        (174,0,_) => 117,
        (175,0,1) => 392,
        (175,0,2) => 393,
        (175,0,_) => 118,
        (176,0,1) => 394,
        (176,0,2) => 395,
        (176,0,_) => 119,
        (177,0,1) => 396,
        (177,0,2) => 397,
        (177,0,_) => 120,
        (178,0,1) => 398,
        (178,0,2) => 399,
        (178,0,_) => 121,
        (179,0,1) => 400,
        (179,0,2) => 401,
        (179,0,_) => 122,
        (180..=182,0,_) => 92,
        (180..=182,1,_) => 298,
        (180..=182,2,_) => 429,
        (183,0,_) => 126,
        (184,0,_) => 127,
        (184,3,_) => 306,
        (185,0,_) => 128,
        (185,3,_) => 307,
        (186,0,1) => 408,
        (186,0,2) => 409,
        (186,0,_) => 129,
        (187,0,_) => 130,
        (187,1,_) => 308,
        (188,0,_) => 131,
        (188,1,_) => 309,
        (189,0,_) => 132,
        (189,3,_) => 310,
        (190,0,1) => 410,
        (190,0,2) => 411,
        (190,0,_) => 133,
        (191,0,1) => 412,
        (191,0,2) => 413,
        (191,0,_) => 134,
        (192,0,_) => 135,
        (193,0,_) => 136,
        (193,1,_) => 312,
        (193,6,_) => 311,
        (194,0,_) => 137,
        (194,3,_) => 313,
        (195,0,_) => 138,
        (195,1,_) => 314,
        (196,0,_) => 139,
        (197,0,_) => 140,
        (197,1,_) => 315,
        (198,0,_) => 141,
        (198,7,_) => 316,
        (199,0,1) => 414,
        (199,0,2) => 415,
        (199,0,_) => 142,
        (200,0,1) => 416,
        (200,0,2) => 417,
        (200,0,_) => 143,
        (201,0,_) => 144,
        (202,0,_) => 145,
        (203,0,_) => 146,
        (204,0,_) => 147,
        (205,0,_) => 148,
        (206,0,_) => 149,
        (207,0,_) => 150,
        (207,1,_) => 317,
        (208,0,_) => 151,
        (209,0,_) => 152,
        (209,3,_) => 318,
        (210,0,_) => 153,
        (210,1,_) => 319,
        (211,0,_) => 154,
        (211,1,_) => 320,
        (212,0,_) => 155,
        (212,7,_) => 321,
        (213,0,_) => 156,
        (213,1,_) => 322,
        (214,0,_) => 157,
        (215,0,_) => 158,
        (216,0,_) => 159,
        (216,1,_) => 323,
        (217,0,1..=3) => 418,
        (217,0,_) => 160,
        (218,0,_) => 161,
        (218,1,_) => 325,
        (218,2,_) => 324,
        (219,0,_) => 162,
        (220,0,_) => 163,
        (221,0,_) => 164,
        (221,1,_) => 329,
        (221,2,0) => 326,
        (221,2,1) => 327,
        (221,2,2) => 328,
        (222,0,_) => 165,
        (222,1,_) => 330,
        (223,0,_) => 166,
        (223,1,_) => 332,
        (223,2,_) => 331,
        (224,0,_) => 167,
        (224,1,_) => 334,
        (224,2,_) => 333,
        (225,0,_) => 168,
        (225,1,_) => 336,
        (225,2,_) => 335,
        (226,0,_) => 169,
        (226,3,_) => 337,
        (301,0,1) => 419,
        (301,0,2) => 420,
        (301,0,_) => 170,
        (302,0,1) => 421,
        (302,0,2) => 422,
        (302,0,_) => 171,
        (303,0,1) => 423,
        (303,0,2) => 424,
        (303,0,_) => 172,
        (400,0,_) => 173,
        (401,0,_) => 174,
        (402,0,_) => 175,
        (403,0,_) => 176,
        (404,0,_) => 177,
        (405,0,_) => 178,
        (406,0,_) => 179,
        (407,0,_) => 180,
        (408,0,_) => 181,
        (409,0,_) => 182,
        (410,0,_) => 183,
        (411,0,_) => 184,
        (412,0,_) => 185,
        (413,0,_) => 186,
        (414,0,_) => 187,
        (415,0,_) => 188,
        (416,0,_) => 189,
        (417,0,_) => 190,
        (418,0,_) => 191,
        (419,0,_) => 192,
        (420,0,_) => 193,
        (421,0,_) => 194,
        (422,0,_) => 195,
        (423,0,_) => 196,
        (424,0,_) => 197,
        (425,0,_) => 198,
        (426,0,_) => 199,
        (427,0,_) => 200,
        (428,0,_) => 201,
        (429,0,_) => 202,
        (430,0,_) => 203,
        (431,0,_) => 204,
        (432,0,_) => 205,
        (433,0,_) => 206,
        (434,0,_) => 207,
        (435,0,_) => 208,
        (436,0,_) => 209,
        (437,0,_) => 210,
        (438,0,_) => 211,
        (439,0,_) => 212,
        (440,0,_) => 213,
        (441,0,_) => 214,
        (442,0,_) => 215,
        (443,0,_) => 216,
        (444,0,_) => 217,
        (445,0,_) => 218,
        (446,0,_) => 219,
        (447,0,_) => 220,
        (448,0,_) => 221,
        (449,0,_) => 222,
        (450,0,_) => 223,
        (451,0,_) => 224,
        (452,0,_) => 225,
        (453,0,_) => 226,
        (454,0,_) => 227,
        (455,0,_) => 228,
        (456,0,_) => 229,
        (457,0,_) => 230,
        (458,0,_) => 231,
        (611,0,_) => 232,
        (612,0,_) => 233,
        (613,0,_) => 234,
        (614,0,_) => 235,
        (615,0,_) => 236,
        (616,0,_) => 237,
        (617,0,_) => 238,
        (618,0,_) => 239,
        (619,0,_) => 240,
        (620,0,_) => 241,
        (621,0,_) => 242,
        (622,0,_) => 243,
        (623,0,_) => 244,
        (624,0,_) => 245,
        _ => return None,
    };
    // Keep the same contact patch while held. Change the fit only if the
    // dimensions of the item or its grasped part have changed.
    let fit = match (index, id, bites, opened) {
        (4, _, 0, false) => 435,
        (29, _, 0, false) => 436,
        (30, _, 0, false) => 437,
        (71, _, 1, _) => 438,
        (71, _, 2, _) => 439,
        (71, _, 3, _) => 440,
        (71, _, 0, false) => 441,
        (72, _, 1, _) => 442,
        (72, _, 2, _) => 443,
        (72, _, 3, _) => 444,
        (72, _, 0, false) => 445,
        (73, _, 1, _) => 446,
        (73, _, 2, _) => 447,
        (73, _, 3, _) => 448,
        (73, _, 0, false) => 449,
        (74, 148, _, _) => 450,
        (76, _, 3, _) => 451,
        (76, _, 0, false) => 452,
        (77, _, 3, _) => 453,
        (77, _, 0, false) => 454,
        (78, _, 3, _) => 455,
        (83, _, 0, false) => 456,
        (84, _, 0, false) => 457,
        (85, _, 0, false) => 458,
        (86, _, 0, false) => 459,
        (87, _, 0, false) => 460,
        (90, _, 0, false) => 461,
        (92, 180..=182, 1, _) => 462,
        (92, 180..=182, 2, _) => 463,
        (92, 180..=182, 3, _) => 464,
        (92, 149, 0, _) => 465,
        (92, 149, 1, _) => 466,
        (92, 149, 2, _) => 467,
        (92, 149, 3, _) => 468,
        (93, _, 0, false) => 469,
        (117, _, 0, false) => 470,
        (120, _, 0, false) => 471,
        (121, _, 0, false) => 472,
        (127, _, 1, _) => 473,
        (127, _, 2, _) => 474,
        (127, _, 3, _) => 475,
        (127, _, 0, false) => 476,
        (128, _, 1, _) => 477,
        (128, _, 2, _) => 478,
        (128, _, 3, _) => 479,
        (128, _, 0, false) => 480,
        (132, _, 1, _) => 481,
        (132, _, 2, _) => 482,
        (132, _, 3, _) => 483,
        (132, _, 0, false) => 484,
        (133, _, 0, false) => 485,
        (165, _, 1, _) => 486,
        (165, _, 2, _) => 487,
        (165, _, 3, _) => 488,
        (165, _, 0, false) => 489,
        (293, _, 1, _) => 490,
        (293, _, 2, _) => 491,
        (294, _, 1, _) => 492,
        (294, _, 2, _) => 493,
        (295, _, 1, _) => 494,
        (295, _, 2, _) => 495,
        (296, _, 1, _) => 496,
        (296, _, 2, _) => 497,
        (425, 86 | 87, _, _) => 498,
        (425, 61, _, _) => 499,
        (425, 147 | 174 | 177 | 178, _, _) => 500,
        (426, 146, _, _) => 501,
        _ => index,
    };
    HAND_FITS.get(*CONTACT_FITS.get(fit)?.get(side)?)
}
// Left and right indices. Unreachable legacy rows keep their original indices
// reserved so the part mask table remains stable.
static CONTACT_FITS: [[usize; 2]; 502] = [
    [0, 1], [2, 3], [4, 5], [6, 7], [8, 9], [12, 13], [14, 15],
    [16, 17], [18, 19], [20, 21], [22, 23], [24, 25], [26, 27], [28, 29],
    [30, 31], [32, 33], [34, 35], [32, 33], [36, 37], [38, 39], [36, 37],
    [40, 41], [40, 41], [42, 43], [44, 45], [46, 47], [48, 49], [50, 51],
    [52, 53], [54, 55], [54, 55], [59, 60], [61, 62], [63, 64], [65, 66],
    [67, 68], [69, 70], [69, 70], [71, 72], [73, 74], [75, 76], [77, 78],
    [79, 80], [81, 81], [82, 83], [84, 85], [86, 86], [87, 88], [89, 90],
    [89, 90], [91, 92], [93, 94], [95, 95], [96, 96], [97, 98], [99, 100],
    [101, 102], [99, 100], [103, 104], [103, 104], [105, 106], [107, 108], [109, 110],
    [109, 110], [111, 111], [111, 111], [111, 111], [101, 102], [112, 113], [114, 115],
    [116, 117], [118, 119], [118, 119], [118, 119], [128, 129], [128, 129], [132, 133],
    [138, 139], [144, 145], [148, 149], [150, 151], [152, 153], [154, 155], [156, 157],
    [160, 161], [164, 165], [168, 169], [172, 173], [71, 72], [176, 177], [178, 179],
    [0, 0], [182, 183], [198, 199], [202, 203], [204, 205], [206, 207], [208, 209],
    [210, 211], [212, 213], [214, 215], [101, 102], [216, 216], [217, 218], [219, 220],
    [219, 220], [221, 222], [101, 102], [101, 223], [101, 223], [224, 225], [224, 225],
    [32, 33], [219, 220], [219, 220], [226, 227], [228, 229], [230, 231], [234, 235],
    [236, 237], [238, 239], [242, 243], [246, 247], [0, 0], [0, 0], [0, 0],
    [248, 249], [250, 251], [250, 251], [260, 261], [262, 263], [264, 265], [250, 251],
    [266, 267], [270, 270], [271, 272], [273, 274], [275, 276], [277, 278], [279, 280],
    [281, 282], [283, 284], [285, 286], [287, 288], [289, 290], [291, 292], [291, 292],
    [293, 294], [295, 296], [291, 292], [297, 298], [299, 300], [301, 302], [303, 304],
    [305, 306], [307, 308], [309, 310], [311, 312], [313, 314], [315, 316], [317, 318],
    [319, 320], [321, 322], [323, 324], [325, 326], [327, 328], [337, 337], [337, 337],
    [337, 337], [338, 339], [340, 340], [341, 342], [343, 344], [345, 346], [347, 348],
    [349, 350], [351, 352], [353, 354], [355, 355], [356, 357], [358, 359], [360, 361],
    [362, 363], [364, 365], [366, 367], [368, 369], [370, 371], [372, 373], [374, 375],
    [376, 377], [378, 379], [380, 381], [382, 383], [384, 385], [386, 387], [388, 389],
    [390, 391], [392, 393], [394, 395], [396, 397], [398, 399], [400, 401], [402, 403],
    [404, 405], [406, 407], [408, 409], [410, 411], [412, 413], [414, 415], [416, 417],
    [418, 419], [420, 421], [422, 423], [424, 425], [426, 427], [428, 429], [382, 383],
    [430, 431], [432, 433], [434, 435], [436, 437], [438, 439], [440, 441], [432, 433],
    [442, 443], [444, 445], [446, 447], [448, 449], [396, 397], [450, 451], [400, 401],
    [452, 453], [454, 455], [454, 455], [454, 455], [454, 455], [454, 455], [454, 455],
    [454, 455], [456, 457], [458, 459], [460, 461], [462, 463], [462, 463], [462, 463],
    [464, 465], [466, 467], [468, 469], [470, 471], [472, 473], [474, 475], [476, 477],
    [478, 479], [480, 480], [481, 482], [483, 484], [485, 485], [486, 486], [487, 488],
    [487, 488], [489, 490], [491, 492], [493, 494], [495, 496], [497, 497], [498, 498],
    [499, 500], [501, 502], [503, 504], [505, 506], [507, 508], [509, 510], [511, 512],
    [513, 513], [514, 515], [516, 517], [518, 519], [518, 519], [520, 521], [522, 523],
    [524, 525], [526, 527], [528, 529], [530, 531], [530, 531], [532, 533], [534, 535],
    [534, 535], [534, 535], [536, 537], [536, 537], [538, 539], [540, 541], [542, 543],
    [548, 549], [554, 555], [560, 561], [566, 567], [568, 569], [570, 570], [571, 572],
    [573, 574], [575, 576], [577, 578], [579, 580], [581, 582], [583, 584], [583, 584],
    [585, 585], [586, 587], [583, 584], [588, 589], [590, 591], [592, 593], [594, 595],
    [596, 596], [597, 598], [599, 599], [600, 600], [601, 601], [602, 603], [604, 604],
    [605, 606], [607, 607], [608, 609], [610, 611], [612, 613], [614, 615], [616, 616],
    [617, 618], [619, 619], [620, 621], [622, 623], [624, 621], [625, 626], [627, 628],
    [629, 630], [631, 632], [633, 634], [635, 636], [637, 637], [638, 639], [640, 641],
    [642, 643], [644, 645], [646, 647], [648, 649], [650, 651], [652, 653], [654, 655],
    [656, 657], [658, 659], [656, 657], [658, 659], [660, 661], [662, 663], [664, 665],
    [666, 667], [668, 669], [670, 671], [672, 673], [674, 675], [676, 677], [678, 679],
    [680, 681], [682, 683], [684, 685], [686, 687], [688, 689], [690, 691], [692, 693],
    [694, 695], [696, 697], [698, 699], [700, 701], [702, 703], [704, 705], [706, 707],
    [708, 709], [710, 711], [712, 713], [714, 715], [672, 673], [674, 675], [716, 717],
    [718, 719], [720, 721], [722, 723], [724, 725], [726, 727], [728, 729], [730, 731],
    [732, 733], [734, 735], [736, 737], [738, 739], [728, 729], [730, 731], [720, 721],
    [722, 723], [740, 741], [742, 743], [0, 0], [0, 0], [0, 0], [0, 0],
    [0, 0], [0, 0], [744, 745], [746, 747], [748, 749], [750, 750], [751, 751],
    [752, 753], [754, 755], [756, 757], [758, 759], [760, 761], [762, 763], [764, 765],
    [766, 767], [768, 769], [770, 771], [772, 773], [774, 775], [776, 777], [784, 785],
    [788, 789], [790, 791], [792, 793], [794, 795], [796, 797], [798, 799], [800, 801],
    [802, 803], [10, 11], [56, 57], [56, 58], [120, 121], [122, 123], [124, 125],
    [126, 127], [120, 121], [122, 123], [124, 125], [126, 127], [120, 121], [122, 123],
    [124, 125], [126, 127], [130, 131], [134, 135], [136, 137], [140, 141], [142, 143],
    [146, 147], [158, 159], [162, 163], [166, 167], [170, 171], [174, 175], [180, 181],
    [184, 185], [186, 187], [188, 189], [190, 191], [192, 193], [194, 195], [196, 197],
    [200, 201], [232, 233], [240, 241], [244, 245], [252, 253], [254, 255], [256, 257],
    [258, 259], [252, 253], [254, 255], [256, 257], [258, 259], [252, 253], [254, 255],
    [256, 257], [258, 259], [268, 269], [329, 330], [331, 332], [333, 334], [335, 336],
    [544, 545], [546, 547], [550, 551], [552, 553], [556, 557], [558, 559], [562, 563],
    [564, 565], [778, 779], [780, 781], [782, 783], [786, 787],
];
static HAND_FITS: [HandFit; 804] = [
    // 001 wrap base left
    HandFit { centre: [0.0000000, -0.0010000, 0.0260000], offset: [0.03139181, 0.02539685, 0.01829841], axes: [1, -2, 3], mirror: 0,
        joints: [[6378, -2825, 7160, 31205], [0, 0, -13554, 29832], [0, 0, -11820, 30561], [-279, -114, -12054, 30468], [0, 0, -18450, 27079], [0, 0, -9686, 31303], [352, 153, -12459, 30303], [0, 0, -18908, 26761], [0, 0, -9985, 31209], [207, 143, -11223, 30784], [0, 0, -18037, 27356], [0, 0, -9610, 31326], [-44, 14, -11440, 30705], [0, 0, -18215, 27238], [0, 0, -9692, 31301]] },
    // 001 wrap base right
    HandFit { centre: [0.0000000, -0.0010000, 0.0260000], offset: [0.03135604, 0.02543603, 0.01841134], axes: [1, -2, 3], mirror: 0,
        joints: [[6379, -2826, 7142, 31209], [0, 0, -13564, 29828], [0, 0, -11820, 30561], [-279, -114, -12062, 30465], [0, 0, -18474, 27062], [0, 0, -9698, 31299], [352, 153, -12497, 30288], [0, 0, -18885, 26778], [0, 0, -9971, 31213], [216, 165, -11194, 30794], [0, 0, -18053, 27345], [0, 0, -9647, 31315], [-42, 15, -11490, 30687], [0, 0, -18251, 27214], [0, 0, -9701, 31298]] },
    // 002 wrap base left
    HandFit { centre: [0.0000000, 0.0220000, -0.0300000], offset: [0.04621922, 0.03928873, 0.01113581], axes: [-1, 2, 3], mirror: 0,
        joints: [[-1100, -10489, -1354, 30994], [0, 0, -14316, 29474], [0, 0, -8710, 31588], [263, 243, -6423, 32129], [0, 0, -16002, 28594], [0, 0, -8151, 31737], [265, 177, -7078, 31992], [0, 0, -16654, 28219], [0, 0, -8700, 31591], [-1361, -935, -4701, 32386], [0, 0, -16150, 28510], [0, 0, -8683, 31596], [-495, -167, -8804, 31558], [0, 0, -20431, 25617], [0, 0, -11197, 30795]] },
    // 002 wrap base right
    HandFit { centre: [0.0000000, 0.0220000, -0.0300000], offset: [0.04497624, 0.03963340, 0.01114893], axes: [-1, 2, 3], mirror: 0,
        joints: [[-1132, -10212, -1249, 31089], [0, 0, -14722, 29274], [0, 0, -8770, 31572], [263, 242, -6402, 32134], [0, 0, -15924, 28637], [0, 0, -8116, 31746], [329, 265, -7096, 31987], [0, 0, -16484, 28319], [0, 0, -8612, 31615], [-1382, -1000, -4840, 32363], [0, 0, -15898, 28652], [0, 0, -8570, 31626], [-349, 845, -10958, 30867], [0, 0, -19662, 26212], [0, 0, -10658, 30985]] },
    // 059 pack base left
    HandFit { centre: [0.0325996, 0.0000000, -0.0909900], offset: [0.02434435, 0.03640465, 0.00154921], axes: [-2, -1, 3], mirror: 1,
        joints: [[10505, -8537, -3254, 29662], [0, 0, -14010, 29621], [0, 0, -5058, 32374], [206, 212, -2214, 32691], [0, 0, -7017, 32007], [0, 0, -3762, 32550], [-117, -19, -3057, 32624], [0, 0, -6638, 32088], [0, 0, -3458, 32584], [-77, -116, -1814, 32716], [0, 0, -6819, 32050], [0, 0, -3744, 32552], [-30, -10, -1947, 32709], [0, 0, -7124, 31983], [0, 0, -3921, 32532]] },
    // 059 pack base right
    HandFit { centre: [0.0325996, 0.0000000, -0.0909900], offset: [0.02306128, 0.03390005, 0.00350082], axes: [-2, -1, 3], mirror: 1,
        joints: [[10979, -9257, -4584, 29094], [0, 0, -13933, 29657], [0, 0, -4985, 32386], [237, 240, -1321, 32739], [0, 0, -7238, 31958], [0, 0, -3913, 32533], [-13, -24, -2725, 32653], [0, 0, -7354, 31931], [0, 0, -3864, 32538], [89, 305, -2263, 32687], [0, 0, -7204, 31965], [0, 0, -3890, 32535], [-69, -77, -1826, 32716], [0, 0, -7159, 31975], [0, 0, -3940, 32529]] },
    // 060 pack base left
    HandFit { centre: [-0.0383742, 0.0000000, -0.0969000], offset: [0.03386128, 0.03841795, 0.00146363], axes: [2, 1, 3], mirror: 1,
        joints: [[2138, -5822, -8631, 30996], [0, 0, -4012, 32520], [0, 0, -4387, 32472], [126, 208, -332, 32764], [0, 0, -6623, 32091], [0, 0, -3629, 32565], [6, 15, -1299, 32741], [0, 0, -7037, 32003], [0, 0, -3826, 32543], [-29, -109, -329, 32765], [0, 0, -6496, 32117], [0, 0, -3641, 32564], [-33, -16, -1023, 32751], [0, 0, -6855, 32042], [0, 0, -3823, 32543]] },
    // 060 pack base right
    HandFit { centre: [-0.0383742, 0.0000000, -0.0969000], offset: [0.03388548, 0.03824601, 0.00285622], axes: [2, 1, 3], mirror: 1,
        joints: [[1962, -5840, -8445, 31055], [0, 0, -3946, 32529], [0, 0, -4420, 32467], [121, 188, -46, 32766], [0, 0, -6450, 32126], [0, 0, -3562, 32573], [387, 131, -1214, 32742], [0, 0, -6704, 32074], [0, 0, -3654, 32563], [-30, -118, -479, 32763], [0, 0, -6510, 32114], [0, 0, -3649, 32563], [-26, -3, -1240, 32744], [0, 0, -6925, 32027], [0, 0, -3845, 32541]] },
    // 061 bar base left
    HandFit { centre: [-0.0126400, 0.0000700, 0.0116200], offset: [0.03571626, 0.04088514, 0.01212501], axes: [3, 2, 1], mirror: 1,
        joints: [[-3509, -6380, 2303, 31865], [0, 0, -10094, 31173], [0, 0, -8004, 31775], [-13, -658, -8309, 31689], [0, 0, -14605, 29332], [0, 0, -7642, 31863], [-129, -115, -8067, 31758], [0, 0, -16125, 28525], [0, 0, -8688, 31594], [-1353, -1013, -6259, 32119], [0, 0, -14952, 29157], [0, 0, -8245, 31713], [-1943, -556, -9978, 31145], [0, 0, -24097, 22203], [0, 0, -13132, 30021]] },
    // 061 bar base right
    HandFit { centre: [-0.0126400, 0.0000700, 0.0116200], offset: [0.04067677, 0.04459450, 0.00473316], axes: [3, 2, 1], mirror: 1,
        joints: [[633, -8619, -2428, 31513], [0, 0, -6199, 32175], [0, 0, -11903, 30529], [-68, -399, -8126, 31741], [0, 0, -12390, 30334], [0, 0, -8391, 31674], [-361, -185, -7698, 31847], [0, 0, -14755, 29257], [0, 0, -9469, 31369], [-1454, -601, -4943, 32354], [0, 0, -15082, 29090], [0, 0, -8374, 31679], [-1690, -362, -9701, 31250], [0, 0, -22434, 23883], [0, 0, -12459, 30306]] },
    // 061 bar sealed left
    HandFit { centre: [-0.0126400, 0.0000700, 0.0116200], offset: [0.03737129, 0.03687519, 0.00200880], axes: [3, 2, 1], mirror: 1,
        joints: [[-2910, -7174, 3198, 31678], [0, 0, -14164, 29548], [0, 0, -14891, 29188], [-108, -34, -8721, 31585], [0, 0, -15162, 29048], [0, 0, -8037, 31766], [-152, -136, -8764, 31573], [0, 0, -16385, 28376], [0, 0, -8781, 31568], [-1358, -608, -6326, 32116], [0, 0, -16140, 28516], [0, 0, -8764, 31573], [-1754, -393, -10315, 31049], [0, 0, -23243, 23097], [0, 0, -12914, 30115]] },
    // 061 bar sealed right
    HandFit { centre: [-0.0126400, 0.0000700, 0.0116200], offset: [0.03776143, 0.03723252, 0.00132484], axes: [3, 2, 1], mirror: 1,
        joints: [[-2903, -7210, 3143, 31676], [0, 0, -14136, 29561], [0, 0, -15195, 29031], [-181, -79, -8865, 31544], [0, 0, -14971, 29147], [0, 0, -7922, 31795], [-115, -110, -8810, 31560], [0, 0, -16348, 28398], [0, 0, -8755, 31576], [-1282, -556, -6233, 32138], [0, 0, -16013, 28588], [0, 0, -8710, 31588], [-1693, -395, -10464, 31003], [0, 0, -23122, 23217], [0, 0, -12829, 30151]] },
    // 062 pack base left
    HandFit { centre: [-0.0593552, -0.0002900, -0.0803300], offset: [0.02683925, 0.03779282, -0.00023929], axes: [2, 1, 3], mirror: 1,
        joints: [[5740, -5717, -6603, 31055], [0, 0, -9698, 31299], [0, 0, -3963, 32526], [252, 219, 308, 32764], [0, 0, -6427, 32131], [0, 0, -3498, 32580], [-25, -72, -579, 32762], [0, 0, -6570, 32102], [0, 0, -3599, 32569], [-59, -114, -473, 32763], [0, 0, -6583, 32099], [0, 0, -3671, 32561], [2, 4, -1539, 32731], [0, 0, -7163, 31974], [0, 0, -3961, 32527]] },
    // 062 pack base right
    HandFit { centre: [-0.0593552, -0.0002900, -0.0803300], offset: [0.02701045, 0.03530618, 0.00111104], axes: [2, 1, 3], mirror: 1,
        joints: [[5028, -5801, -6270, 31232], [0, 0, -9365, 31400], [0, 0, -3990, 32523], [11, 435, 669, 32757], [0, 0, -7409, 31918], [0, 0, -4818, 32411], [-30, -93, -475, 32763], [0, 0, -6595, 32096], [0, 0, -3607, 32568], [28, 194, -577, 32761], [0, 0, -6713, 32072], [0, 0, -3709, 32556], [-14, -32, -1798, 32718], [0, 0, -7350, 31932], [0, 0, -4022, 32519]] },
    // 063 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1304600], offset: [0.06582971, 0.03692622, -0.00464016], axes: [1, -2, 3], mirror: 1,
        joints: [[-3634, -14104, -3692, 29119], [0, 0, -8582, 31623], [0, 0, -5568, 32291], [3, -1, -7615, 31870], [0, 0, -12416, 30324], [0, 0, -6100, 32194], [152, 119, -8175, 31730], [0, 0, -12744, 30187], [0, 0, -6320, 32152], [-25, -21, -6781, 32058], [0, 0, -11926, 30520], [0, 0, -5956, 32221], [-172, -149, -6082, 32197], [0, 0, -11563, 30659], [0, 0, -5826, 32245]] },
    // 063 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1304600], offset: [0.06593257, 0.03691969, -0.00467015], axes: [1, -2, 3], mirror: 1,
        joints: [[-3549, -13936, -3867, 29187], [0, 0, -8677, 31597], [0, 0, -5576, 32289], [-4, -6, -7584, 31877], [0, 0, -12416, 30324], [0, 0, -6094, 32195], [155, 123, -8270, 31706], [0, 0, -12802, 30163], [0, 0, -6339, 32148], [-26, -22, -6812, 32051], [0, 0, -11959, 30507], [0, 0, -5962, 32220], [-164, -141, -6154, 32183], [0, 0, -11609, 30642], [0, 0, -5840, 32242]] },
    // 064 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1272700], offset: [0.06732124, 0.04863321, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-2399, -12469, -1622, 30163], [0, 0, -12116, 30445], [0, 0, -6376, 32141], [-2, -14, -4689, 32430], [0, 0, -10686, 30976], [0, 0, -5466, 32308], [71, 311, -5919, 32226], [0, 0, -11655, 30624], [0, 0, -5747, 32259], [-244, -268, -3674, 32558], [0, 0, -10378, 31080], [0, 0, -5403, 32318], [65, -307, -3286, 32600], [0, 0, -10148, 31156], [0, 0, -5264, 32341]] },
    // 064 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1272700], offset: [0.06796026, 0.04831618, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-2364, -12569, -1646, 30123], [0, 0, -12100, 30451], [0, 0, -6379, 32140], [-7, -27, -4776, 32417], [0, 0, -10697, 30972], [0, 0, -5476, 32306], [74, 315, -5977, 32216], [0, 0, -11695, 30609], [0, 0, -5767, 32256], [-248, -274, -3816, 32542], [0, 0, -10426, 31064], [0, 0, -5410, 32317], [-348, -366, -3438, 32582], [0, 0, -10587, 31009], [0, 0, -5601, 32285]] },
    // 065 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1096300], offset: [0.06508601, 0.03952504, -0.00455538], axes: [1, -2, 3], mirror: 1,
        joints: [[-3281, -13652, -4060, 29327], [0, 0, -8490, 31648], [0, 0, -5283, 32338], [73, 55, -6871, 32038], [0, 0, -11887, 30535], [0, 0, -5929, 32226], [113, 95, -7699, 31849], [0, 0, -12237, 30396], [0, 0, -6035, 32206], [-64, -55, -6234, 32168], [0, 0, -11348, 30739], [0, 0, -5662, 32274], [-314, -271, -5297, 32333], [0, 0, -10785, 30941], [0, 0, -5442, 32312]] },
    // 065 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1096300], offset: [0.06510001, 0.03953694, -0.00455539], axes: [1, -2, 3], mirror: 1,
        joints: [[-3254, -13563, -4124, 29362], [0, 0, -8543, 31634], [0, 0, -5286, 32338], [72, 54, -6923, 32027], [0, 0, -11908, 30527], [0, 0, -5931, 32226], [113, 94, -7694, 31851], [0, 0, -12215, 30405], [0, 0, -6027, 32208], [-62, -54, -6277, 32160], [0, 0, -11359, 30735], [0, 0, -5661, 32274], [-310, -267, -5366, 32322], [0, 0, -10793, 30938], [0, 0, -5439, 32312]] },
    // 066 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1180600], offset: [0.06578860, 0.04582580, 0.00034741], axes: [1, -2, 3], mirror: 1,
        joints: [[-2913, -12494, -3307, 29969], [0, 0, -10357, 31087], [0, 0, -7300, 31944], [72, 75, -5613, 32283], [0, 0, -11269, 30768], [0, 0, -5621, 32281], [93, 85, -6646, 32086], [0, 0, -11773, 30579], [0, 0, -5846, 32241], [-144, -98, -4736, 32423], [0, 0, -10673, 30980], [0, 0, -5412, 32317], [-434, -464, -3311, 32593], [0, 0, -10044, 31190], [0, 0, -5211, 32350]] },
    // 066 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1180600], offset: [0.06586807, 0.04581047, -0.00000828], axes: [1, -2, 3], mirror: 1,
        joints: [[-2921, -12485, -3317, 29971], [0, 0, -10395, 31074], [0, 0, -7280, 31948], [78, 69, -5636, 32278], [0, 0, -11270, 30768], [0, 0, -5617, 32282], [93, 86, -6666, 32082], [0, 0, -11778, 30577], [0, 0, -5847, 32241], [-172, 2, -4757, 32419], [0, 0, -10647, 30989], [0, 0, -5357, 32326], [-469, -501, -3436, 32579], [0, 0, -10062, 31184], [0, 0, -5208, 32350]] },
    // 067 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1323700], offset: [0.06609621, 0.03962702, 0.00000039], axes: [1, -2, 3], mirror: 1,
        joints: [[-3659, -13912, -3254, 29260], [0, 0, -9774, 31275], [0, 0, -5294, 32337], [18, 14, -6678, 32079], [0, 0, -11772, 30579], [0, 0, -5768, 32255], [103, 84, -7404, 31919], [0, 0, -12129, 30439], [0, 0, -5956, 32221], [-55, -49, -5965, 32219], [0, 0, -11275, 30766], [0, 0, -5620, 32281], [-283, -250, -5009, 32380], [0, 0, -10706, 30969], [0, 0, -5412, 32317]] },
    // 067 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1323700], offset: [0.06603070, 0.03949720, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3653, -13909, -3254, 29262], [0, 0, -9735, 31287], [0, 0, -5290, 32337], [19, 15, -6662, 32083], [0, 0, -11751, 30587], [0, 0, -5770, 32255], [102, 83, -7418, 31916], [0, 0, -12131, 30439], [0, 0, -5966, 32219], [-48, -41, -5992, 32214], [0, 0, -11282, 30764], [0, 0, -5637, 32278], [-293, -261, -5004, 32380], [0, 0, -10724, 30962], [0, 0, -5416, 32316]] },
    // 068 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1306400], offset: [0.06655271, 0.03946248, -0.00125343], axes: [1, -2, 3], mirror: 1,
        joints: [[-4013, -13800, -3598, 29226], [0, 0, -9651, 31314], [0, 0, -5259, 32342], [28, 24, -7010, 32008], [0, 0, -12005, 30489], [0, 0, -5887, 32234], [104, 88, -7700, 31849], [0, 0, -12301, 30370], [0, 0, -6036, 32206], [-48, -40, -6362, 32143], [0, 0, -11460, 30698], [0, 0, -5714, 32265], [-245, -236, -5581, 32286], [0, 0, -10982, 30872], [0, 0, -5536, 32296]] },
    // 068 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1306400], offset: [0.06645699, 0.03940101, -0.00125870], axes: [1, -2, 3], mirror: 1,
        joints: [[-4015, -13801, -3593, 29226], [0, 0, -9643, 31316], [0, 0, -5256, 32343], [26, 23, -7030, 32004], [0, 0, -11984, 30497], [0, 0, -5875, 32236], [104, 88, -7711, 31847], [0, 0, -12293, 30374], [0, 0, -6032, 32207], [-48, -40, -6368, 32142], [0, 0, -11450, 30701], [0, 0, -5708, 32266], [-246, -237, -5578, 32287], [0, 0, -10970, 30876], [0, 0, -5532, 32297]] },
    // 069 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0840000], offset: [0.05590335, 0.03496283, 0.00010370], axes: [1, -2, 3], mirror: 1,
        joints: [[-3264, -11975, -2713, 30203], [0, 0, -11826, 30558], [0, 0, -5695, 32268], [59, 48, -8145, 31738], [0, 0, -14158, 29550], [0, 0, -7138, 31980], [84, 55, -8809, 31561], [0, 0, -14453, 29407], [0, 0, -7300, 31944], [-133, -94, -7326, 31937], [0, 0, -13550, 29834], [0, 0, -6947, 32022], [-534, -383, -6236, 32161], [0, 0, -13241, 29972], [0, 0, -6955, 32020]] },
    // 069 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0840000], offset: [0.05592215, 0.03496282, 0.00010370], axes: [1, -2, 3], mirror: 1,
        joints: [[-3265, -11976, -2711, 30203], [0, 0, -11826, 30559], [0, 0, -5695, 32268], [59, 48, -8142, 31739], [0, 0, -14162, 29549], [0, 0, -7140, 31980], [84, 55, -8806, 31561], [0, 0, -14452, 29408], [0, 0, -7298, 31944], [-133, -94, -7325, 31937], [0, 0, -13550, 29834], [0, 0, -6947, 32022], [-534, -383, -6234, 32162], [0, 0, -13249, 29969], [0, 0, -6962, 32019]] },
    // 070 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0926900], offset: [0.06575749, 0.03859878, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3881, -13809, -3466, 29256], [0, 0, -9592, 31332], [0, 0, -5332, 32330], [16, 12, -6955, 32020], [0, 0, -11957, 30508], [0, 0, -5860, 32239], [103, 82, -7666, 31857], [0, 0, -12320, 30363], [0, 0, -6055, 32203], [-55, -49, -6250, 32165], [0, 0, -11496, 30684], [0, 0, -5748, 32259], [-251, -221, -5324, 32330], [0, 0, -10943, 30886], [0, 0, -5520, 32299]] },
    // 070 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0926900], offset: [0.06573974, 0.03857668, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3879, -13807, -3470, 29257], [0, 0, -9591, 31332], [0, 0, -5332, 32330], [16, 12, -6957, 32020], [0, 0, -11958, 30507], [0, 0, -5861, 32239], [103, 82, -7668, 31857], [0, 0, -12321, 30362], [0, 0, -6055, 32203], [-55, -49, -6251, 32165], [0, 0, -11497, 30684], [0, 0, -5748, 32259], [-251, -221, -5324, 32330], [0, 0, -10943, 30886], [0, 0, -5520, 32299]] },
    // 071 pack base left
    HandFit { centre: [-0.0499995, 0.0000000, -0.0713800], offset: [0.03049118, 0.03940485, 0.00942580], axes: [2, 1, 3], mirror: 1,
        joints: [[591, -3389, -6670, 31896], [0, 0, -5890, 32233], [0, 0, -6386, 32139], [166, 88, -22, 32766], [0, 0, -6090, 32196], [0, 0, -3399, 32590], [-32, -82, -901, 32754], [0, 0, -6310, 32154], [0, 0, -3469, 32583], [-180, -490, -555, 32758], [0, 0, -6627, 32090], [0, 0, -3713, 32556], [-20, -59, -1434, 32736], [0, 0, -7556, 31884], [0, 0, -4199, 32497]] },
    // 071 pack base right
    HandFit { centre: [-0.0499995, 0.0000000, -0.0713800], offset: [0.03005441, 0.04000694, 0.01172304], axes: [2, 1, 3], mirror: 1,
        joints: [[637, -3933, -7489, 31650], [0, 0, -6230, 32169], [0, 0, -6402, 32136], [234, 108, 203, 32765], [0, 0, -6314, 32153], [0, 0, -3458, 32584], [19, 64, -588, 32762], [0, 0, -6622, 32091], [0, 0, -3593, 32569], [-84, -170, -254, 32765], [0, 0, -6357, 32144], [0, 0, -3531, 32576], [-72, -207, -2136, 32697], [0, 0, -7451, 31909], [0, 0, -4073, 32513]] },
    // 072 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0958700], offset: [0.06147062, 0.03640837, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-4019, -12944, -3004, 29681], [0, 0, -11153, 30810], [0, 0, -5358, 32326], [13, 16, -7885, 31804], [0, 0, -12444, 30312], [0, 0, -6121, 32190], [101, 75, -8279, 31704], [0, 0, -13172, 30003], [0, 0, -6537, 32108], [-74, -58, -6660, 32083], [0, 0, -12511, 30284], [0, 0, -6327, 32150], [-322, -288, -5887, 32231], [0, 0, -11702, 30606], [0, 0, -5959, 32221]] },
    // 072 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0958700], offset: [0.06158889, 0.03559078, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-4157, -13077, -2811, 29622], [0, 0, -11229, 30783], [0, 0, -5613, 32283], [14, 21, -7715, 31846], [0, 0, -12946, 30101], [0, 0, -6385, 32139], [102, 77, -8350, 31685], [0, 0, -13343, 29927], [0, 0, -6612, 32093], [-73, -63, -6823, 32049], [0, 0, -12560, 30264], [0, 0, -6378, 32140], [-283, -259, -6412, 32131], [0, 0, -11278, 30765], [0, 0, -5744, 32260]] },
    // 073 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0833800], offset: [0.06197871, 0.03635081, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-4049, -12999, -2992, 29654], [0, 0, -10939, 30887], [0, 0, -5327, 32331], [30, 35, -7531, 31890], [0, 0, -12882, 30129], [0, 0, -6378, 32140], [100, 75, -8254, 31710], [0, 0, -13183, 29998], [0, 0, -6524, 32111], [-70, -55, -6797, 32054], [0, 0, -12311, 30367], [0, 0, -6194, 32176], [-344, -274, -5867, 32234], [0, 0, -11770, 30580], [0, 0, -5975, 32218]] },
    // 073 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0833800], offset: [0.06159856, 0.03632574, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-4044, -13093, -2968, 29616], [0, 0, -10959, 30880], [0, 0, -5329, 32331], [31, 36, -7523, 31892], [0, 0, -12883, 30128], [0, 0, -6377, 32140], [100, 74, -8243, 31713], [0, 0, -13177, 30001], [0, 0, -6523, 32111], [-70, -55, -6802, 32053], [0, 0, -12314, 30365], [0, 0, -6193, 32176], [-346, -275, -5854, 32237], [0, 0, -11763, 30583], [0, 0, -5974, 32218]] },
    // 075 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0653200], offset: [0.06582391, 0.03720250, 0.00046476], axes: [1, -2, 3], mirror: 1,
        joints: [[-2851, -13071, -5245, 29448], [0, 0, -6989, 32013], [0, 0, -5211, 32350], [-17, -32, -8173, 31731], [0, 0, -12730, 30193], [0, 0, -6217, 32172], [-31, -23, -9021, 31501], [0, 0, -13248, 29969], [0, 0, -6463, 32123], [-20, -14, -8066, 31759], [0, 0, -12624, 30238], [0, 0, -6247, 32166], [174, 122, -8503, 31644], [0, 0, -12729, 30193], [0, 0, -6321, 32152]] },
    // 075 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0653200], offset: [0.06575386, 0.03718339, 0.00049732], axes: [1, -2, 3], mirror: 1,
        joints: [[-2882, -13069, -5208, 29452], [0, 0, -6977, 32016], [0, 0, -5219, 32349], [-26, -40, -8182, 31729], [0, 0, -12726, 30195], [0, 0, -6214, 32172], [-30, -22, -9016, 31502], [0, 0, -13236, 29975], [0, 0, -6458, 32124], [-21, -14, -8095, 31751], [0, 0, -12623, 30238], [0, 0, -6247, 32166], [189, 134, -8472, 31652], [0, 0, -12694, 30208], [0, 0, -6304, 32155]] },
    // 076 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0653200], offset: [0.06324636, 0.03709049, -0.00010442], axes: [1, -2, 3], mirror: 1,
        joints: [[-2528, -12658, -5140, 29676], [0, 0, -7112, 31986], [0, 0, -5523, 32298], [-46, -22, -8382, 31677], [0, 0, -12925, 30110], [0, 0, -6314, 32153], [-32, -23, -9211, 31446], [0, 0, -13441, 29883], [0, 0, -6559, 32104], [8, 7, -8179, 31730], [0, 0, -12803, 30162], [0, 0, -6347, 32146], [134, 91, -8354, 31684], [0, 0, -12795, 30165], [0, 0, -6370, 32142]] },
    // 076 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0653200], offset: [0.06338720, 0.03724744, -0.00005065], axes: [1, -2, 3], mirror: 1,
        joints: [[-2538, -12652, -5127, 29679], [0, 0, -7141, 31979], [0, 0, -5538, 32296], [-49, -19, -8373, 31679], [0, 0, -12918, 30113], [0, 0, -6311, 32154], [-32, -23, -9193, 31451], [0, 0, -13428, 29889], [0, 0, -6553, 32105], [-8, -4, -8155, 31736], [0, 0, -12790, 30168], [0, 0, -6342, 32147], [153, 108, -8354, 31684], [0, 0, -12804, 30162], [0, 0, -6375, 32141]] },
    // 078 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1010000], offset: [0.06680031, 0.03552143, -0.00877836], axes: [1, -2, 3], mirror: 1,
        joints: [[-2656, -14430, -3042, 29140], [0, 0, -11178, 30802], [0, 0, -8286, 31702], [73, 80, -9069, 31487], [0, 0, -12748, 30185], [0, 0, -6158, 32183], [630, 693, -8765, 31559], [0, 0, -12520, 30281], [0, 0, -6033, 32207], [-139, -184, -5133, 32362], [0, 0, -10415, 31068], [0, 0, -5262, 32342], [-1291, -1770, -1551, 32657], [0, 0, -8372, 31679], [0, 0, -4398, 32470]] },
    // 078 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1010000], offset: [0.06668974, 0.03533309, -0.00911270], axes: [1, -2, 3], mirror: 1,
        joints: [[-2641, -14454, -3035, 29130], [0, 0, -11155, 30810], [0, 0, -8263, 31708], [78, 86, -9115, 31473], [0, 0, -12775, 30174], [0, 0, -6168, 32181], [632, 694, -8817, 31544], [0, 0, -12542, 30272], [0, 0, -6044, 32205], [-137, -182, -5218, 32348], [0, 0, -10411, 31069], [0, 0, -5266, 32341], [-1297, -1787, -1610, 32653], [0, 0, -8417, 31668], [0, 0, -4422, 32467]] },
    // 080 round base left
    HandFit { centre: [-0.0002500, 0.0001000, 0.0339100], offset: [0.04841905, 0.02525718, 0.00451505], axes: [1, -2, 3], mirror: 1,
        joints: [[-3698, -11741, -3921, 30113], [0, 0, -10385, 31078], [0, 0, -5121, 32364], [72, 49, -10099, 31172], [0, 0, -15313, 28969], [0, 0, -7690, 31852], [39, 28, -10154, 31154], [0, 0, -15338, 28956], [0, 0, -7736, 31841], [141, -10, -9377, 31396], [0, 0, -14647, 29311], [0, 0, -7403, 31920], [-97, -52, -10466, 31051], [0, 0, -15550, 28842], [0, 0, -7994, 31777]] },
    // 080 round base right
    HandFit { centre: [-0.0002500, 0.0001000, 0.0339100], offset: [0.04886040, 0.02512870, 0.00505990], axes: [1, -2, 3], mirror: 1,
        joints: [[-3488, -12201, -3919, 29955], [0, 0, -10385, 31078], [0, 0, -5633, 32279], [69, 47, -10066, 31182], [0, 0, -15281, 28986], [0, 0, -7682, 31854], [39, 28, -10170, 31149], [0, 0, -15350, 28949], [0, 0, -7739, 31840], [110, 63, -9327, 31411], [0, 0, -14730, 29270], [0, 0, -7497, 31898], [-124, -103, -10657, 30985], [0, 0, -15401, 28922], [0, 0, -7832, 31817]] },
    // 081 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0052600], offset: [0.01459684, 0.03584048, -0.01240083], axes: [3, 2, 1], mirror: 0,
        joints: [[-726, -634, 4185, 32484], [0, 0, -2013, 32705], [0, 0, -1635, 32726], [119, -545, -9642, 31311], [0, 0, -5924, 32227], [0, 0, -2757, 32651], [-197, -548, -7769, 31827], [0, 0, -6752, 32064], [0, 0, -2929, 32636], [-99, 81, -4182, 32499], [0, 0, -5819, 32246], [0, 0, -2639, 32661], [-68, 196, -741, 32758], [0, 0, -3886, 32536], [0, 0, -1834, 32716]] },
    // 081 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0052600], offset: [0.02999933, 0.04115110, -0.02334634], axes: [3, 2, 1], mirror: 0,
        joints: [[580, 403, 7873, 31799], [0, 0, -2104, 32699], [0, 0, -1635, 32726], [81, -528, -3872, 32533], [0, 0, -6095, 32195], [0, 0, -2848, 32643], [-241, -601, -6978, 32009], [0, 0, -7459, 31907], [0, 0, -3207, 32610], [-61, 158, -6801, 32053], [0, 0, -7287, 31947], [0, 0, -3202, 32610], [-63, 965, -4795, 32400], [0, 0, -6528, 32110], [0, 0, -3065, 32623]] },
    // 082 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0056500], offset: [0.01491581, 0.03573316, -0.01198734], axes: [3, 2, 1], mirror: 0,
        joints: [[-735, -2542, 5199, 32244], [0, 0, -1870, 32714], [0, 0, -1605, 32728], [232, -429, -9581, 31331], [0, 0, -5935, 32225], [0, 0, -2762, 32650], [-200, -535, -7731, 31837], [0, 0, -6791, 32056], [0, 0, -2941, 32635], [-80, 122, -4142, 32504], [0, 0, -5900, 32231], [0, 0, -2659, 32659], [-142, 125, -700, 32759], [0, 0, -3992, 32523], [0, 0, -1854, 32714]] },
    // 082 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0056500], offset: [0.03035942, 0.04115349, -0.02303847], axes: [3, 2, 1], mirror: 0,
        joints: [[670, 363, 8107, 31739], [0, 0, -2024, 32704], [0, 0, -1605, 32728], [79, -533, -3899, 32530], [0, 0, -6104, 32194], [0, 0, -2851, 32643], [-237, -597, -7032, 31997], [0, 0, -7486, 31900], [0, 0, -3215, 32609], [-77, 129, -6820, 32049], [0, 0, -7307, 31942], [0, 0, -3208, 32610], [-67, 959, -4809, 32398], [0, 0, -6545, 32107], [0, 0, -3072, 32623]] },
    // 083 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0052900], offset: [0.01411060, 0.03618274, -0.01018981], axes: [3, 2, 1], mirror: 0,
        joints: [[-697, -2616, 5470, 32194], [0, 0, -1997, 32706], [0, 0, -1616, 32727], [113, -546, -9051, 31487], [0, 0, -5939, 32224], [0, 0, -2761, 32650], [-198, -506, -7577, 31874], [0, 0, -6716, 32071], [0, 0, -2915, 32637], [-82, 104, -4098, 32509], [0, 0, -5794, 32251], [0, 0, -2617, 32662], [-130, 277, -341, 32764], [0, 0, -4128, 32506], [0, 0, -2048, 32703]] },
    // 083 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0052900], offset: [0.02976158, 0.04195893, -0.02213230], axes: [3, 2, 1], mirror: 0,
        joints: [[676, 101, 8743, 31572], [0, 0, -2086, 32701], [0, 0, -1616, 32727], [65, -557, -3973, 32520], [0, 0, -6101, 32194], [0, 0, -2850, 32643], [-228, -577, -7044, 31995], [0, 0, -7386, 31924], [0, 0, -3185, 32612], [-33, 207, -6843, 32044], [0, 0, -7248, 31955], [0, 0, -3182, 32612], [-87, 924, -4744, 32408], [0, 0, -6461, 32124], [0, 0, -3036, 32626]] },
    // 084 bar base left
    HandFit { centre: [-0.0134800, 0.0012900, 0.0210000], offset: [0.04716845, 0.03618927, 0.00174126], axes: [3, 2, 1], mirror: 1,
        joints: [[-1478, -10216, -2356, 31009], [0, 0, -12682, 30213], [0, 0, -8830, 31555], [69, 46, -8799, 31563], [0, 0, -15185, 29036], [0, 0, -7827, 31819], [9, -5, -9084, 31483], [0, 0, -15433, 28905], [0, 0, -7999, 31776], [-171, -125, -8030, 31767], [0, 0, -14808, 29230], [0, 0, -7762, 31834], [-645, -417, -6737, 32058], [0, 0, -13878, 29683], [0, 0, -7311, 31941]] },
    // 084 bar base right
    HandFit { centre: [-0.0134800, 0.0012900, 0.0210000], offset: [0.04680707, 0.03759098, 0.00196454], axes: [3, 2, 1], mirror: 1,
        joints: [[-1579, -10407, -2277, 30947], [0, 0, -12802, 30163], [0, 0, -8907, 31533], [-41, -29, -8986, 31511], [0, 0, -15558, 28838], [0, 0, -8038, 31766], [11, -5, -9300, 31419], [0, 0, -15594, 28818], [0, 0, -8091, 31752], [492, -924, -8359, 31666], [0, 0, -14010, 29621], [0, 0, -7482, 31901], [-663, -407, -6752, 32054], [0, 0, -14206, 29527], [0, 0, -7453, 31908]] },
    // 085 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.02121284, 0.03891291, -0.01079329], axes: [2, -3, 1], mirror: 0,
        joints: [[2552, -5778, 3932, 31911], [0, 0, -2351, 32683], [0, 0, -1450, 32735], [200, -406, -6272, 32158], [0, 0, -7659, 31859], [0, 0, -3562, 32573], [38, 178, -5730, 32262], [0, 0, -7230, 31959], [0, 0, -3309, 32599], [-17, 276, -4150, 32502], [0, 0, -6461, 32124], [0, 0, -3043, 32625], [-56, 887, -3108, 32607], [0, 0, -5989, 32215], [0, 0, -2917, 32637]] },
    // 085 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.02122814, 0.03908241, -0.01060701], axes: [2, -3, 1], mirror: 0,
        joints: [[2557, -5809, 3899, 31909], [0, 0, -2351, 32683], [0, 0, -1450, 32735], [191, -418, -6231, 32166], [0, 0, -7662, 31859], [0, 0, -3565, 32572], [49, 187, -5678, 32271], [0, 0, -7218, 31962], [0, 0, -3303, 32600], [-18, 275, -4112, 32507], [0, 0, -6376, 32141], [0, 0, -3014, 32628], [-56, 887, -3091, 32609], [0, 0, -5955, 32221], [0, 0, -2903, 32638]] },
    // 086 bar base left
    HandFit { centre: [-0.0320000, -0.0000000, 0.0107400], offset: [0.04327285, 0.03364560, -0.01801748], axes: [-2, 3, 1], mirror: 1,
        joints: [[-3304, -5175, -3075, 32039], [0, 0, -14267, 29498], [0, 0, -15474, 28883], [-2073, -1688, -9638, 31203], [0, 0, -14841, 29214], [0, 0, -7954, 31787], [-303, -217, -7666, 31855], [0, 0, -13513, 29851], [0, 0, -7381, 31925], [-1451, -1008, -5584, 32239], [0, 0, -12847, 30144], [0, 0, -7303, 31943], [-1260, -274, -8654, 31577], [0, 0, -19194, 26557], [0, 0, -10897, 30902]] },
    // 086 bar base right
    HandFit { centre: [-0.0320000, -0.0000000, 0.0107400], offset: [0.04333399, 0.03347799, -0.01813504], axes: [-2, 3, 1], mirror: 1,
        joints: [[-3444, -5140, -3041, 32034], [0, 0, -14406, 29430], [0, 0, -15026, 29118], [-2050, -1657, -9564, 31229], [0, 0, -14753, 29258], [0, 0, -7917, 31796], [-300, -214, -7666, 31856], [0, 0, -13484, 29864], [0, 0, -7377, 31926], [-1453, -1011, -5595, 32237], [0, 0, -12885, 30127], [0, 0, -7322, 31939], [-1251, -271, -8671, 31573], [0, 0, -19142, 26594], [0, 0, -10871, 30911]] },
    // 086 bar sealed left
    HandFit { centre: [-0.0320000, -0.0000000, 0.0107400], offset: [0.04420942, 0.03647199, -0.02258682], axes: [-2, 3, 1], mirror: 1,
        joints: [[-3720, -6747, -3007, 31706], [0, 0, -13747, 29744], [0, 0, -15657, 28784], [-3519, -1549, -7577, 31646], [0, 0, -15005, 29130], [0, 0, -6661, 32083], [-1147, 282, -7190, 31946], [0, 0, -11366, 30733], [0, 0, -6806, 32052], [-1505, -994, -4727, 32374], [0, 0, -12458, 30306], [0, 0, -7204, 31965], [-1321, -272, -8156, 31707], [0, 0, -19798, 26110], [0, 0, -11275, 30766]] },
    // 086 bar sealed right
    HandFit { centre: [-0.0320000, -0.0000000, 0.0107400], offset: [0.04407393, 0.04011048, -0.02202836], axes: [-2, 3, 1], mirror: 1,
        joints: [[-4382, -7328, -2963, 31496], [0, 0, -14620, 29325], [0, 0, -14149, 29555], [-2063, -1910, -9531, 31224], [0, 0, -14410, 29428], [0, 0, -7949, 31788], [569, -514, -4830, 32400], [0, 0, -14212, 29524], [0, 0, -5266, 32341], [-2030, -1501, -5912, 32130], [0, 0, -10323, 31098], [0, 0, -5861, 32239], [-1425, -219, -8554, 31598], [0, 0, -19623, 26242], [0, 0, -11268, 30768]] },
    // 087 bar sealed right
    HandFit { centre: [-0.0320000, -0.0000000, 0.0107400], offset: [0.04532112, 0.04348484, -0.02150664], axes: [-2, 3, 1], mirror: 1,
        joints: [[-4023, -7907, -2877, 31412], [0, 0, -14349, 29458], [0, 0, -14497, 29386], [-2218, -1829, -9087, 31350], [0, 0, -14370, 29448], [0, 0, -8239, 31714], [786, -1211, -4029, 32486], [0, 0, -14636, 29317], [0, 0, -5441, 32312], [-2022, -1657, -6503, 32009], [0, 0, -8989, 31510], [0, 0, -5616, 32282], [-1166, -293, -8887, 31516], [0, 0, -19271, 26501], [0, 0, -10975, 30874]] },
    // 088 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.03137794, 0.03163655, -0.00099393], axes: [2, -3, 1], mirror: 0,
        joints: [[821, 1734, 6162, 32125], [0, 0, -3524, 32577], [0, 0, -1595, 32728], [63, -583, -3348, 32590], [0, 0, -5792, 32251], [0, 0, -2703, 32655], [52, 203, -4589, 32443], [0, 0, -6397, 32137], [0, 0, -2873, 32641], [17, 340, -2928, 32634], [0, 0, -5729, 32262], [0, 0, -2769, 32650], [-84, 786, -2683, 32647], [0, 0, -5683, 32270], [0, 0, -2803, 32647]] },
    // 088 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.03137718, 0.03114710, -0.00086312], axes: [2, -3, 1], mirror: 0,
        joints: [[846, 1733, 6151, 32127], [0, 0, -3525, 32577], [0, 0, -1595, 32728], [79, -566, -3402, 32585], [0, 0, -5792, 32251], [0, 0, -2706, 32655], [52, 206, -4666, 32432], [0, 0, -6401, 32136], [0, 0, -2872, 32641], [11, 328, -3002, 32628], [0, 0, -5714, 32265], [0, 0, -2749, 32652], [-84, 786, -2697, 32646], [0, 0, -5663, 32274], [0, 0, -2793, 32648]] },
    // 089 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0068500], offset: [0.03122055, 0.03118438, -0.00069724], axes: [2, -3, 1], mirror: 0,
        joints: [[835, 1742, 6157, 32125], [0, 0, -3527, 32577], [0, 0, -1595, 32728], [75, -570, -3432, 32582], [0, 0, -5764, 32256], [0, 0, -2690, 32656], [48, 199, -4693, 32429], [0, 0, -6347, 32146], [0, 0, -2851, 32643], [22, 357, -2974, 32630], [0, 0, -5750, 32259], [0, 0, -2777, 32649], [-84, 786, -2695, 32646], [0, 0, -5681, 32271], [0, 0, -2802, 32647]] },
    // 089 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0068500], offset: [0.03127148, 0.03133181, -0.00075110], axes: [2, -3, 1], mirror: 0,
        joints: [[837, 1692, 6140, 32131], [0, 0, -3529, 32576], [0, 0, -1595, 32728], [77, -566, -3381, 32587], [0, 0, -5777, 32254], [0, 0, -2699, 32656], [51, 204, -4644, 32435], [0, 0, -6393, 32137], [0, 0, -2869, 32641], [13, 334, -2976, 32630], [0, 0, -5727, 32263], [0, 0, -2761, 32650], [-84, 786, -2697, 32646], [0, 0, -5672, 32272], [0, 0, -2797, 32647]] },
    // 090 palm base left
    HandFit { centre: [0.0000000, 0.0002500, 0.0189300], offset: [0.03728479, 0.02470651, -0.00278606], axes: [2, -3, 1], mirror: 1,
        joints: [[3780, -3947, -1438, 32276], [0, 0, -5874, 32236], [0, 0, -1826, 32716], [226, -145, -2617, 32661], [0, 0, -5322, 32332], [0, 0, -2550, 32668], [31, 44, -2529, 32669], [0, 0, -5268, 32341], [0, 0, -2517, 32670], [-30, 216, -2231, 32690], [0, 0, -5112, 32366], [0, 0, -2462, 32674], [-91, 722, -2134, 32689], [0, 0, -5087, 32370], [0, 0, -2483, 32673]] },
    // 090 palm base right
    HandFit { centre: [0.0000000, 0.0002500, 0.0189300], offset: [0.03941217, 0.02744999, -0.00424730], axes: [2, -3, 1], mirror: 1,
        joints: [[3944, -3763, -1437, 32278], [0, 0, -5874, 32236], [0, 0, -1826, 32716], [226, -145, -2617, 32661], [0, 0, -5322, 32332], [0, 0, -2550, 32668], [31, 44, -2529, 32669], [0, 0, -5268, 32341], [0, 0, -2517, 32670], [-30, 216, -2231, 32690], [0, 0, -5112, 32366], [0, 0, -2462, 32674], [-91, 722, -2134, 32689], [0, 0, -5087, 32370], [0, 0, -2483, 32673]] },
    // 091 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0066700], offset: [0.03072801, 0.02839231, -0.00103272], axes: [2, -3, 1], mirror: 0,
        joints: [[836, 1900, 6385, 32072], [0, 0, -3122, 32618], [0, 0, -1735, 32721], [41, -600, -2635, 32655], [0, 0, -5132, 32363], [0, 0, -2430, 32677], [62, 160, -3879, 32536], [0, 0, -5916, 32229], [0, 0, -2720, 32654], [-86, 251, -2376, 32680], [0, 0, -5440, 32312], [0, 0, -2679, 32657], [-97, 786, -2195, 32684], [0, 0, -5340, 32329], [0, 0, -2668, 32658]] },
    // 091 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0066700], offset: [0.03073815, 0.02843752, -0.00026017], axes: [2, -3, 1], mirror: 0,
        joints: [[843, 1925, 6404, 32066], [0, 0, -3122, 32618], [0, 0, -1735, 32721], [38, -615, -2734, 32647], [0, 0, -4915, 32396], [0, 0, -2298, 32686], [23, 163, -3833, 32542], [0, 0, -5870, 32237], [0, 0, -2710, 32655], [152, 428, -2267, 32685], [0, 0, -5585, 32288], [0, 0, -2766, 32650], [-97, 786, -2198, 32684], [0, 0, -5339, 32329], [0, 0, -2667, 32658]] },
    // 092 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.02107187, 0.03857499, -0.01058722], axes: [2, -3, 1], mirror: 0,
        joints: [[2657, -5816, 4519, 31818], [0, 0, -2374, 32681], [0, 0, -1450, 32735], [210, -395, -6307, 32151], [0, 0, -7653, 31861], [0, 0, -3548, 32574], [52, 195, -5749, 32258], [0, 0, -7309, 31941], [0, 0, -3324, 32598], [-16, 278, -4174, 32499], [0, 0, -6442, 32127], [0, 0, -3030, 32627], [-56, 887, -3101, 32608], [0, 0, -5976, 32217], [0, 0, -2911, 32637]] },
    // 092 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.02136747, 0.03921008, -0.01049968], axes: [2, -3, 1], mirror: 0,
        joints: [[2603, -5791, 3785, 31922], [0, 0, -2346, 32683], [0, 0, -1450, 32735], [177, -439, -6267, 32159], [0, 0, -7628, 31867], [0, 0, -3551, 32574], [56, 204, -5740, 32260], [0, 0, -7228, 31960], [0, 0, -3309, 32599], [-19, 272, -4160, 32501], [0, 0, -6404, 32135], [0, 0, -3021, 32627], [-56, 887, -3109, 32607], [0, 0, -5965, 32220], [0, 0, -2907, 32638]] },
    // 093 bar base left
    HandFit { centre: [-0.0154800, 0.0000200, 0.0225300], offset: [0.04299943, 0.04667613, 0.01676356], axes: [3, 2, 1], mirror: 1,
        joints: [[-135, -7206, -1906, 31908], [0, 0, -13660, 29784], [0, 0, -9394, 31392], [173, 115, -6390, 32137], [0, 0, -13248, 29969], [0, 0, -7035, 32003], [0, 0, -7504, 31896], [0, 0, -13721, 29756], [0, 0, -7287, 31946], [-276, -126, -5046, 32375], [0, 0, -12344, 30353], [0, 0, -6826, 32048], [78, 233, -4412, 32468], [0, 0, -11870, 30541], [0, 0, -6436, 32129]] },
    // 093 bar base right
    HandFit { centre: [-0.0154800, 0.0000200, 0.0225300], offset: [0.04307771, 0.04655999, 0.01679379], axes: [3, 2, 1], mirror: 1,
        joints: [[-171, -7260, -1880, 31897], [0, 0, -13638, 29794], [0, 0, -9388, 31393], [173, 117, -6414, 32132], [0, 0, -13268, 29961], [0, 0, -7055, 31998], [-2, -4, -7519, 31893], [0, 0, -13808, 29716], [0, 0, -7329, 31937], [-280, -134, -5000, 32382], [0, 0, -12345, 30352], [0, 0, -6826, 32048], [80, 236, -4350, 32476], [0, 0, -11833, 30556], [0, 0, -6423, 32131]] },
    // 095 bar base left
    HandFit { centre: [-0.0154800, 0.0000200, 0.0215300], offset: [0.04151666, 0.04692930, 0.02048049], axes: [3, 2, 1], mirror: 1,
        joints: [[344, -7323, -2055, 31870], [0, 0, -13653, 29787], [0, 0, -8714, 31587], [179, 127, -6042, 32204], [0, 0, -13448, 29880], [0, 0, -7193, 31968], [-5, -2, -7136, 31981], [0, 0, -14097, 29580], [0, 0, -7529, 31890], [-292, -128, -4869, 32402], [0, 0, -12497, 30290], [0, 0, -6955, 32020], [357, 398, -5014, 32377], [0, 0, -12519, 30281], [0, 0, -6794, 32055]] },
    // 095 bar base right
    HandFit { centre: [-0.0154800, 0.0000200, 0.0215300], offset: [0.04140267, 0.04690097, 0.02064745], axes: [3, 2, 1], mirror: 1,
        joints: [[344, -7289, -2059, 31878], [0, 0, -13652, 29788], [0, 0, -8708, 31589], [178, 127, -6111, 32191], [0, 0, -13451, 29879], [0, 0, -7195, 31967], [5, 11, -7241, 31957], [0, 0, -14068, 29593], [0, 0, -7511, 31895], [-291, -125, -4772, 32416], [0, 0, -12421, 30321], [0, 0, -6928, 32026], [354, 395, -4994, 32380], [0, 0, -12511, 30285], [0, 0, -6793, 32055]] },
    // 096 bar base left
    HandFit { centre: [-0.0154800, 0.0000200, 0.0215400], offset: [0.04137142, 0.04697341, 0.02044134], axes: [3, 2, 1], mirror: 1,
        joints: [[234, -7203, -2097, 31896], [0, 0, -13662, 29783], [0, 0, -8793, 31565], [167, 119, -6217, 32171], [0, 0, -13375, 29913], [0, 0, -7112, 31986], [16, 16, -7244, 31956], [0, 0, -13913, 29667], [0, 0, -7407, 31919], [-292, -129, -4916, 32395], [0, 0, -12389, 30335], [0, 0, -6903, 32032], [347, 390, -5057, 32370], [0, 0, -12457, 30307], [0, 0, -6761, 32062]] },
    // 096 bar base right
    HandFit { centre: [-0.0154800, 0.0000200, 0.0215400], offset: [0.04154486, 0.04696930, 0.02063583], axes: [3, 2, 1], mirror: 1,
        joints: [[209, -7233, -2081, 31890], [0, 0, -13642, 29792], [0, 0, -8787, 31567], [168, 120, -6164, 32181], [0, 0, -13352, 29923], [0, 0, -7118, 31985], [28, 29, -7257, 31953], [0, 0, -13979, 29636], [0, 0, -7436, 31912], [-291, -126, -4797, 32412], [0, 0, -12359, 30347], [0, 0, -6890, 32034], [352, 393, -5017, 32376], [0, 0, -12465, 30303], [0, 0, -6769, 32060]] },
    // 097 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0214600], offset: [0.06089054, 0.03741738, -0.00866434], axes: [1, -2, 3], mirror: 1,
        joints: [[-3710, -12511, -3022, 29904], [0, 0, -11281, 30764], [0, 0, -5840, 32242], [36, 111, -7893, 31802], [0, 0, -12647, 30228], [0, 0, -6261, 32163], [-198, -158, -8605, 31616], [0, 0, -13195, 29993], [0, 0, -6581, 32099], [-229, -202, -7467, 31903], [0, 0, -12299, 30371], [0, 0, -6181, 32179], [-22, -19, -7791, 31827], [0, 0, -12778, 30173], [0, 0, -6482, 32120]] },
    // 097 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0214600], offset: [0.06041131, 0.03743309, -0.00827377], axes: [1, -2, 3], mirror: 1,
        joints: [[-3450, -12609, -3515, 29840], [0, 0, -10907, 30898], [0, 0, -5429, 32314], [-55, -41, -7724, 31843], [0, 0, -12788, 30168], [0, 0, -6352, 32145], [14, 22, -8647, 31605], [0, 0, -13069, 30048], [0, 0, -6537, 32108], [-313, -270, -7397, 31918], [0, 0, -12371, 30342], [0, 0, -6220, 32171], [-61, -56, -7881, 31805], [0, 0, -12665, 30221], [0, 0, -6397, 32136]] },
    // 098 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0055200], offset: [0.03012982, 0.03118496, -0.00098848], axes: [2, -3, 1], mirror: 0,
        joints: [[803, 1503, 6146, 32140], [0, 0, -3531, 32576], [0, 0, -1600, 32728], [72, -575, -3459, 32579], [0, 0, -5816, 32247], [0, 0, -2711, 32655], [49, 203, -4707, 32426], [0, 0, -6421, 32132], [0, 0, -2873, 32641], [8, 326, -3025, 32625], [0, 0, -5736, 32261], [0, 0, -2762, 32650], [-90, 776, -2700, 32646], [0, 0, -5669, 32273], [0, 0, -2798, 32647]] },
    // 098 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0055200], offset: [0.03014725, 0.03112648, -0.00098047], axes: [2, -3, 1], mirror: 0,
        joints: [[813, 1484, 6135, 32143], [0, 0, -3532, 32576], [0, 0, -1600, 32728], [72, -575, -3446, 32580], [0, 0, -5807, 32248], [0, 0, -2709, 32655], [49, 202, -4706, 32427], [0, 0, -6405, 32135], [0, 0, -2868, 32641], [8, 326, -3033, 32625], [0, 0, -5737, 32261], [0, 0, -2762, 32650], [-90, 776, -2700, 32646], [0, 0, -5667, 32273], [0, 0, -2797, 32647]] },
    // 099 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.03138439, 0.03149028, -0.00114270], axes: [2, -3, 1], mirror: 0,
        joints: [[836, 1717, 6177, 32123], [0, 0, -3521, 32577], [0, 0, -1595, 32728], [61, -600, -3387, 32586], [0, 0, -5774, 32254], [0, 0, -2694, 32656], [54, 194, -4631, 32438], [0, 0, -6368, 32142], [0, 0, -2859, 32642], [20, 347, -2933, 32634], [0, 0, -5737, 32261], [0, 0, -2774, 32649], [-84, 786, -2685, 32647], [0, 0, -5684, 32270], [0, 0, -2803, 32647]] },
    // 099 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.03141403, 0.03144059, -0.00078621], axes: [2, -3, 1], mirror: 0,
        joints: [[844, 1705, 6129, 32132], [0, 0, -3525, 32577], [0, 0, -1595, 32728], [74, -570, -3360, 32589], [0, 0, -5780, 32253], [0, 0, -2701, 32656], [52, 206, -4620, 32439], [0, 0, -6402, 32136], [0, 0, -2873, 32641], [15, 335, -2958, 32631], [0, 0, -5728, 32263], [0, 0, -2763, 32650], [-84, 786, -2690, 32647], [0, 0, -5675, 32272], [0, 0, -2799, 32647]] },
    // 100 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0964100], offset: [0.06288270, 0.03820320, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3515, -13340, -3363, 29530], [0, 0, -9871, 31245], [0, 0, -5517, 32299], [31, 24, -7165, 31974], [0, 0, -12266, 30385], [0, 0, -6052, 32203], [89, 69, -7899, 31800], [0, 0, -12595, 30250], [0, 0, -6225, 32170], [-70, -57, -6435, 32129], [0, 0, -11744, 30590], [0, 0, -5899, 32232], [-351, -289, -5429, 32311], [0, 0, -11182, 30800], [0, 0, -5673, 32272]] },
    // 101 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0042400], offset: [0.01559818, 0.03472125, -0.01100700], axes: [3, 2, 1], mirror: 0,
        joints: [[-742, -920, 3992, 32501], [0, 0, -2013, 32705], [0, 0, -1656, 32725], [194, -539, -11105, 30823], [0, 0, -6182, 32179], [0, 0, -2874, 32641], [-189, -512, -8681, 31591], [0, 0, -7040, 32002], [0, 0, -3068, 32623], [-133, 71, -4932, 32393], [0, 0, -6299, 32156], [0, 0, -2863, 32642], [-170, 314, -1529, 32729], [0, 0, -3744, 32552], [0, 0, -1347, 32739]] },
    // 101 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0042400], offset: [0.02887238, 0.04116119, -0.02324629], axes: [3, 2, 1], mirror: 0,
        joints: [[578, 207, 7758, 31829], [0, 0, -2097, 32700], [0, 0, -1656, 32725], [80, -525, -3875, 32533], [0, 0, -6114, 32192], [0, 0, -2866, 32641], [-257, -599, -7007, 32002], [0, 0, -7559, 31883], [0, 0, -3235, 32607], [-79, 132, -6738, 32066], [0, 0, -7338, 31935], [0, 0, -3231, 32607], [-73, 946, -4824, 32396], [0, 0, -6585, 32099], [0, 0, -3090, 32621]] },
    // 102 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1180700], offset: [0.06387630, 0.04785616, -0.00010799], axes: [1, -2, 3], mirror: 1,
        joints: [[-2361, -12984, -2736, 29867], [0, 0, -10569, 31016], [0, 0, -6269, 32162], [80, 68, -4718, 32425], [0, 0, -11082, 30836], [0, 0, -5663, 32274], [73, 62, -5795, 32250], [0, 0, -11703, 30606], [0, 0, -5926, 32227], [-245, -248, -3641, 32562], [0, 0, -10554, 31021], [0, 0, -5519, 32299], [-532, -465, -3244, 32598], [0, 0, -10412, 31069], [0, 0, -5436, 32313]] },
    // 102 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1180700], offset: [0.06412260, 0.04755864, -0.00005521], axes: [1, -2, 3], mirror: 1,
        joints: [[-2417, -13017, -2688, 29852], [0, 0, -10626, 30996], [0, 0, -6254, 32165], [88, 78, -4556, 32449], [0, 0, -10963, 30878], [0, 0, -5611, 32283], [71, 58, -5726, 32263], [0, 0, -11631, 30633], [0, 0, -5900, 32232], [-249, -259, -3920, 32530], [0, 0, -10641, 30991], [0, 0, -5536, 32296], [-524, -459, -3345, 32588], [0, 0, -10402, 31072], [0, 0, -5426, 32315]] },
    // 103 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1047600], offset: [0.05735890, 0.03557220, -0.00621440], axes: [1, -2, 3], mirror: 1,
        joints: [[-3408, -12406, -2952, 29991], [0, 0, -10923, 30893], [0, 0, -5665, 32274], [55, 40, -7835, 31816], [0, 0, -13509, 29853], [0, 0, -6785, 32057], [85, 60, -8528, 31638], [0, 0, -13821, 29710], [0, 0, -6948, 32022], [-122, -90, -7053, 31999], [0, 0, -12908, 30118], [0, 0, -6594, 32097], [-503, -370, -5987, 32209], [0, 0, -12296, 30372], [0, 0, -6335, 32149]] },
    // 104 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1301200], offset: [0.06607531, 0.03875707, 0.00000068], axes: [1, -2, 3], mirror: 1,
        joints: [[-3801, -13806, -3121, 29307], [0, 0, -9814, 31263], [0, 0, -5278, 32339], [12, 8, -6897, 32033], [0, 0, -11921, 30522], [0, 0, -5833, 32244], [106, 86, -7587, 31876], [0, 0, -12284, 30377], [0, 0, -6021, 32209], [-42, -35, -6162, 32182], [0, 0, -11462, 30697], [0, 0, -5704, 32267], [-278, -244, -5239, 32343], [0, 0, -10907, 30898], [0, 0, -5476, 32306]] },
    // 104 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1301200], offset: [0.06544910, 0.03925260, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3655, -13811, -3226, 29311], [0, 0, -9848, 31252], [0, 0, -5319, 32332], [17, 15, -6744, 32065], [0, 0, -11844, 30552], [0, 0, -5813, 32247], [105, 84, -7497, 31898], [0, 0, -12221, 30403], [0, 0, -6007, 32212], [-46, -40, -6050, 32204], [0, 0, -11375, 30729], [0, 0, -5683, 32270], [-293, -258, -5061, 32371], [0, 0, -10794, 30938], [0, 0, -5449, 32311]] },
    // 105 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1307500], offset: [0.06885756, 0.04113992, -0.00303880], axes: [1, -2, 3], mirror: 1,
        joints: [[-3297, -14037, -4045, 29145], [0, 0, -8458, 31657], [0, 0, -5408, 32318], [-1, -10, -6704, 32074], [0, 0, -11451, 30701], [0, 0, -5619, 32282], [90, 79, -7391, 31922], [0, 0, -11881, 30537], [0, 0, -5842, 32242], [-60, -53, -6008, 32211], [0, 0, -11108, 30827], [0, 0, -5543, 32295], [-266, -227, -5298, 32334], [0, 0, -10697, 30972], [0, 0, -5387, 32321]] },
    // 105 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1307500], offset: [0.06873245, 0.04096065, -0.00303880], axes: [1, -2, 3], mirror: 1,
        joints: [[-3289, -14039, -4052, 29144], [0, 0, -8462, 31656], [0, 0, -5407, 32318], [-1, -10, -6733, 32068], [0, 0, -11454, 30700], [0, 0, -5622, 32281], [90, 80, -7447, 31909], [0, 0, -11878, 30538], [0, 0, -5838, 32243], [-59, -53, -6025, 32208], [0, 0, -11087, 30834], [0, 0, -5538, 32296], [-268, -229, -5265, 32339], [0, 0, -10665, 30983], [0, 0, -5377, 32323]] },
    // 107 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1046800], offset: [0.05884306, 0.03645852, 0.00113170], axes: [1, -2, 3], mirror: 1,
        joints: [[-3745, -12430, -3162, 29919], [0, 0, -11092, 30833], [0, 0, -4877, 32402], [42, 18, -7801, 31825], [0, 0, -13311, 29941], [0, 0, -6639, 32087], [72, 92, -8423, 31666], [0, 0, -13680, 29775], [0, 0, -6851, 32043], [-90, -68, -6982, 32014], [0, 0, -12790, 30168], [0, 0, -6503, 32115], [-447, -335, -6059, 32197], [0, 0, -12264, 30385], [0, 0, -6296, 32157]] },
    // 107 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1046800], offset: [0.05877451, 0.03652231, 0.00113170], axes: [1, -2, 3], mirror: 1,
        joints: [[-3755, -12482, -3136, 29899], [0, 0, -11074, 30839], [0, 0, -4880, 32402], [42, 17, -7829, 31818], [0, 0, -13323, 29936], [0, 0, -6643, 32086], [73, 93, -8452, 31658], [0, 0, -13689, 29771], [0, 0, -6854, 32042], [-92, -70, -6957, 32020], [0, 0, -12773, 30175], [0, 0, -6496, 32117], [-449, -336, -6037, 32201], [0, 0, -12251, 30390], [0, 0, -6290, 32158]] },
    // 108 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1229100], offset: [0.06810238, 0.03854141, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3775, -14155, -3825, 29059], [0, 0, -8900, 31535], [0, 0, -5871, 32237], [41, -15, -6868, 32039], [0, 0, -11828, 30558], [0, 0, -5818, 32246], [72, 113, -7653, 31860], [0, 0, -12139, 30435], [0, 0, -5972, 32218], [-14, -13, -6312, 32153], [0, 0, -11417, 30714], [0, 0, -5727, 32263], [-231, -200, -5509, 32299], [0, 0, -11003, 30864], [0, 0, -5562, 32292]] },
    // 108 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1229100], offset: [0.06808824, 0.03820960, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3940, -14114, -3705, 29073], [0, 0, -8777, 31570], [0, 0, -5639, 32278], [36, -10, -6922, 32028], [0, 0, -11851, 30549], [0, 0, -5819, 32246], [73, 113, -7695, 31850], [0, 0, -12171, 30423], [0, 0, -5979, 32217], [-12, -11, -6354, 32145], [0, 0, -11447, 30703], [0, 0, -5734, 32261], [-226, -195, -5558, 32291], [0, 0, -11037, 30852], [0, 0, -5571, 32290]] },
    // 109 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0929700], offset: [0.06930340, 0.03816110, -0.01456290], axes: [1, -2, 3], mirror: 1,
        joints: [[-4263, -14961, -2964, 28686], [0, 0, -9125, 31471], [0, 0, -6335, 32149], [-10, -9, -6399, 32136], [0, 0, -11296, 30758], [0, 0, -5560, 32292], [88, 77, -7021, 32006], [0, 0, -11660, 30622], [0, 0, -5749, 32259], [-59, -55, -5564, 32291], [0, 0, -10824, 30928], [0, 0, -5424, 32315], [-328, -312, -4511, 32452], [0, 0, -10228, 31130], [0, 0, -5178, 32355]] },
    // 110 handle base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1940000], offset: [0.03160560, 0.02826240, 0.00100000], axes: [3, -2, -1], mirror: 1,
        joints: [[1958, -6008, -3825, 31924], [0, 0, -13553, 29833], [0, 0, -8285, 31702], [-368, -133, -12038, 30473], [0, 0, -20098, 25880], [0, 0, -10751, 30953], [193, 79, -12596, 30248], [0, 0, -20258, 25755], [0, 0, -10808, 30933], [-314, -60, -11183, 30798], [0, 0, -19338, 26452], [0, 0, -10382, 31079], [-939, -280, -13261, 29948], [0, 0, -23311, 23027], [0, 0, -12570, 30260]] },
    // 111 handle base left
    HandFit { centre: [0.0000000, -0.0190000, 0.2630000], offset: [0.03614766, 0.02979917, -0.01895998], axes: [2, 3, -1], mirror: 0,
        joints: [[-8452, -6171, 8872, 29756], [0, 0, -14591, 29339], [0, 0, -4879, 32402], [-55, 422, -13684, 29770], [0, 0, -14944, 29161], [0, 0, -9662, 31310], [169, 85, -13833, 29703], [0, 0, -17361, 27790], [0, 0, -9902, 31235], [-138, -58, -11053, 30846], [0, 0, -16207, 28478], [0, 0, -9397, 31391], [128, 339, -13831, 29703], [0, 0, -20560, 25514], [0, 0, -11311, 30753]] },
    // 111 handle base right
    HandFit { centre: [0.0000000, -0.0190000, 0.2630000], offset: [0.03150792, 0.03409301, -0.01094533], axes: [2, 3, -1], mirror: 0,
        joints: [[-8474, -7771, 6905, 29896], [0, 0, -15635, 28796], [0, 0, -1758, 32720], [-1192, -414, -13186, 29970], [0, 0, -16984, 28022], [0, 0, -9638, 31318], [114, -602, -13431, 29881], [0, 0, -17131, 27932], [0, 0, -11173, 30803], [-531, -255, -11261, 30765], [0, 0, -15925, 28637], [0, 0, -10280, 31113], [-607, -266, -12752, 30177], [0, 0, -22925, 23412], [0, 0, -11787, 30573]] },
    // 112 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0536900], offset: [0.06405787, 0.03756986, 0.00034820], axes: [1, -2, 3], mirror: 1,
        joints: [[-2843, -13125, -4800, 29501], [0, 0, -7016, 32007], [0, 0, -5498, 32303], [-6, -16, -7850, 31813], [0, 0, -12565, 30262], [0, 0, -6152, 32184], [-30, -22, -8791, 31566], [0, 0, -13173, 30003], [0, 0, -6443, 32127], [-24, -15, -7804, 31824], [0, 0, -12578, 30257], [0, 0, -6244, 32167], [97, 60, -8109, 31748], [0, 0, -12703, 30205], [0, 0, -6337, 32148]] },
    // 112 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0536900], offset: [0.06404673, 0.03757110, 0.00041584], axes: [1, -2, 3], mirror: 1,
        joints: [[-2786, -13127, -4869, 29494], [0, 0, -7090, 31991], [0, 0, -5501, 32302], [-8, -19, -7858, 31811], [0, 0, -12536, 30274], [0, 0, -6136, 32187], [-29, -21, -8795, 31565], [0, 0, -13161, 30008], [0, 0, -6437, 32128], [-25, -15, -7804, 31824], [0, 0, -12573, 30259], [0, 0, -6242, 32167], [96, 60, -8118, 31745], [0, 0, -12705, 30204], [0, 0, -6337, 32148]] },
    // 113 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.06258357, 0.03716430, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3962, -12964, -3640, 29609], [0, 0, -10416, 31067], [0, 0, -4222, 32494], [28, 13, -7485, 31901], [0, 0, -12718, 30198], [0, 0, -6299, 32156], [72, 97, -8124, 31744], [0, 0, -13135, 30019], [0, 0, -6531, 32109], [-92, -66, -6500, 32116], [0, 0, -12541, 30272], [0, 0, -6353, 32145], [-365, -280, -5730, 32259], [0, 0, -11938, 30515], [0, 0, -6094, 32195]] },
    // 113 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.06214171, 0.03652846, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-4030, -12945, -3618, 29610], [0, 0, -9932, 31226], [0, 0, -4227, 32493], [23, 1, -7582, 31878], [0, 0, -12742, 30188], [0, 0, -6337, 32148], [73, 98, -8177, 31730], [0, 0, -13235, 29975], [0, 0, -6599, 32096], [-79, -62, -6755, 32063], [0, 0, -12384, 30337], [0, 0, -6265, 32163], [-366, -285, -5869, 32234], [0, 0, -11888, 30534], [0, 0, -6065, 32201]] },
    // 115 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0674400], offset: [0.04759078, 0.03902767, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-1635, -10014, -2889, 31022], [0, 0, -11838, 30554], [0, 0, -6229, 32169], [59, -3, -8742, 31579], [0, 0, -14870, 29198], [0, 0, -7699, 31850], [34, 22, -9352, 31404], [0, 0, -15126, 29067], [0, 0, -7830, 31818], [-131, -87, -7952, 31787], [0, 0, -14069, 29593], [0, 0, -7386, 31924], [-1026, -825, -5919, 32201], [0, 0, -12537, 30274], [0, 0, -6658, 32084]] },
    // 115 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0674400], offset: [0.04710609, 0.03877869, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-1621, -9977, -2908, 31033], [0, 0, -11766, 30582], [0, 0, -6190, 32177], [57, -4, -8785, 31567], [0, 0, -14896, 29185], [0, 0, -7710, 31847], [34, 22, -9395, 31391], [0, 0, -15140, 29059], [0, 0, -7835, 31816], [-129, -86, -8015, 31771], [0, 0, -14073, 29591], [0, 0, -7386, 31924], [-1018, -823, -5999, 32186], [0, 0, -12479, 30298], [0, 0, -6625, 32090]] },
    // 117 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0604200], offset: [0.06479373, 0.03789226, 0.00099572], axes: [1, -2, 3], mirror: 1,
        joints: [[-2768, -13287, -4830, 29430], [0, 0, -7062, 31997], [0, 0, -5480, 32306], [-21, -31, -7722, 31844], [0, 0, -12440, 30314], [0, 0, -6085, 32197], [-26, -20, -8674, 31598], [0, 0, -13049, 30057], [0, 0, -6381, 32140], [-6, 3, -7709, 31847], [0, 0, -12441, 30313], [0, 0, -6179, 32179], [95, 66, -7881, 31805], [0, 0, -12484, 30296], [0, 0, -6225, 32170]] },
    // 117 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0604200], offset: [0.06482628, 0.03793411, 0.00104183], axes: [1, -2, 3], mirror: 1,
        joints: [[-2764, -13279, -4838, 29433], [0, 0, -7065, 31996], [0, 0, -5480, 32306], [-13, -24, -7744, 31839], [0, 0, -12471, 30301], [0, 0, -6101, 32194], [-28, -21, -8676, 31597], [0, 0, -13052, 30055], [0, 0, -6383, 32139], [-6, 3, -7704, 31849], [0, 0, -12439, 30314], [0, 0, -6178, 32179], [96, 67, -7890, 31803], [0, 0, -12488, 30294], [0, 0, -6227, 32170]] },
    // 118 pack base left
    HandFit { centre: [-0.0558453, -0.0000000, -0.0764000], offset: [0.03026668, 0.03689049, 0.00543436], axes: [2, 1, 3], mirror: 1,
        joints: [[1061, -4655, -7056, 31640], [0, 0, -7439, 31911], [0, 0, -6729, 32069], [186, 105, 150, 32766], [0, 0, -6319, 32152], [0, 0, -3509, 32579], [5, -13, -706, 32759], [0, 0, -6453, 32125], [0, 0, -3503, 32579], [-27, -125, -441, 32764], [0, 0, -6416, 32133], [0, 0, -3591, 32570], [-21, -63, -1512, 32732], [0, 0, -7053, 31999], [0, 0, -3906, 32533]] },
    // 118 pack base right
    HandFit { centre: [-0.0558453, -0.0000000, -0.0764000], offset: [0.02981138, 0.03500841, 0.00629298], axes: [2, 1, 3], mirror: 1,
        joints: [[908, -4770, -7106, 31617], [0, 0, -7107, 31987], [0, 0, -6643, 32087], [215, 207, 253, 32765], [0, 0, -6291, 32157], [0, 0, -3462, 32584], [8, -14, -581, 32762], [0, 0, -6578, 32100], [0, 0, -3628, 32566], [50, 64, -457, 32764], [0, 0, -6377, 32140], [0, 0, -3561, 32573], [-73, -176, -1469, 32733], [0, 0, -7095, 31990], [0, 0, -3942, 32529]] },
    // 119 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0915800], offset: [0.06182050, 0.03645092, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3906, -12796, -3566, 29698], [0, 0, -10642, 30991], [0, 0, -3844, 32541], [80, -29, -7644, 31863], [0, 0, -13149, 30013], [0, 0, -6505, 32115], [65, 98, -8152, 31737], [0, 0, -13648, 29790], [0, 0, -6852, 32043], [-100, -79, -6779, 32058], [0, 0, -12753, 30183], [0, 0, -6477, 32120], [-382, -304, -5959, 32217], [0, 0, -12316, 30364], [0, 0, -6306, 32154]] },
    // 119 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0915800], offset: [0.06062827, 0.03578870, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3931, -12804, -3532, 29695], [0, 0, -10672, 30981], [0, 0, -3866, 32538], [99, -76, -7770, 31832], [0, 0, -13106, 30032], [0, 0, -6500, 32116], [70, 100, -8410, 31669], [0, 0, -13504, 29855], [0, 0, -6738, 32067], [-95, -72, -6956, 32020], [0, 0, -12637, 30232], [0, 0, -6410, 32134], [-398, -304, -6025, 32204], [0, 0, -12104, 30449], [0, 0, -6199, 32175]] },
    // 121 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0684500], offset: [0.05944690, 0.03707340, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3389, -12806, -2951, 29824], [0, 0, -10928, 30891], [0, 0, -5612, 32283], [52, 39, -7368, 31928], [0, 0, -13041, 30060], [0, 0, -6507, 32114], [96, 67, -8093, 31752], [0, 0, -13378, 29912], [0, 0, -6683, 32078], [-105, -78, -6588, 32098], [0, 0, -12470, 30301], [0, 0, -6336, 32149], [-507, -369, -5537, 32290], [0, 0, -11877, 30539], [0, 0, -6102, 32194]] },
    // 125 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0047900], offset: [0.02936206, 0.03151394, -0.00079473], axes: [2, -3, 1], mirror: 0,
        joints: [[888, 1576, 6073, 32149], [0, 0, -3510, 32578], [0, 0, -1597, 32728], [68, -578, -3417, 32583], [0, 0, -5766, 32256], [0, 0, -2698, 32656], [26, 216, -4667, 32432], [0, 0, -6383, 32139], [0, 0, -2888, 32639], [13, 334, -2984, 32629], [0, 0, -5711, 32265], [0, 0, -2758, 32651], [-80, 791, -2713, 32645], [0, 0, -5671, 32272], [0, 0, -2797, 32647]] },
    // 125 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0047900], offset: [0.02935775, 0.03120943, -0.00078273], axes: [2, -3, 1], mirror: 0,
        joints: [[898, 1571, 6076, 32148], [0, 0, -3512, 32578], [0, 0, -1597, 32728], [70, -578, -3424, 32582], [0, 0, -5784, 32252], [0, 0, -2697, 32656], [49, 202, -4681, 32430], [0, 0, -6398, 32136], [0, 0, -2864, 32642], [14, 337, -3022, 32626], [0, 0, -5728, 32262], [0, 0, -2762, 32650], [-81, 791, -2726, 32644], [0, 0, -5676, 32272], [0, 0, -2799, 32647]] },
    // 126 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.02432323, 0.04577595, 0.00524066], axes: [2, -3, 1], mirror: 0,
        joints: [[2225, -6115, 3362, 31938], [0, 0, -2128, 32698], [0, 0, -1984, 32707], [1647, 2426, -1303, 32609], [0, 0, -12537, 30274], [0, 0, -4511, 32455], [90, -26, -5202, 32351], [0, 0, -7208, 31964], [0, 0, -3705, 32557], [105, 272, -5186, 32353], [0, 0, -6231, 32169], [0, 0, -3104, 32620], [-176, 921, -3529, 32563], [0, 0, -6133, 32188], [0, 0, -2854, 32642]] },
    // 126 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.02414471, 0.04377314, 0.00111321], axes: [2, -3, 1], mirror: 0,
        joints: [[2146, -6070, 2880, 31999], [0, 0, -2321, 32685], [0, 0, -1448, 32735], [-424, 1446, -3280, 32568], [0, 0, -10217, 31133], [0, 0, -4443, 32464], [-41, 94, -5408, 32317], [0, 0, -7570, 31881], [0, 0, -3517, 32578], [-104, 64, -4789, 32415], [0, 0, -6650, 32085], [0, 0, -3139, 32616], [70, 866, -3356, 32583], [0, 0, -6045, 32205], [0, 0, -3208, 32610]] },
    // 127 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0045800], offset: [0.02915103, 0.03117078, -0.00086578], axes: [2, -3, 1], mirror: 0,
        joints: [[815, 1540, 6146, 32138], [0, 0, -3532, 32576], [0, 0, -1597, 32728], [70, -580, -3473, 32577], [0, 0, -5783, 32253], [0, 0, -2699, 32656], [49, 203, -4711, 32426], [0, 0, -6391, 32138], [0, 0, -2868, 32641], [13, 334, -3022, 32626], [0, 0, -5733, 32262], [0, 0, -2762, 32650], [-87, 783, -2723, 32644], [0, 0, -5676, 32272], [0, 0, -2799, 32647]] },
    // 127 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0045800], offset: [0.02918743, 0.03130291, -0.00089411], axes: [2, -3, 1], mirror: 0,
        joints: [[818, 1503, 6134, 32142], [0, 0, -3533, 32576], [0, 0, -1597, 32728], [68, -585, -3424, 32582], [0, 0, -5781, 32253], [0, 0, -2699, 32656], [50, 203, -4670, 32432], [0, 0, -6403, 32135], [0, 0, -2866, 32641], [14, 335, -3010, 32627], [0, 0, -5730, 32262], [0, 0, -2762, 32650], [-87, 783, -2727, 32644], [0, 0, -5680, 32271], [0, 0, -2801, 32647]] },
    // 128 pack base left
    HandFit { centre: [0.0515167, 0.0000000, -0.0619400], offset: [0.02407190, 0.03811583, 0.00697459], axes: [-2, 1, -3], mirror: 1,
        joints: [[6399, -5757, -6032, 31036], [0, 0, -11396, 30721], [0, 0, -3595, 32569], [253, 271, 545, 32760], [0, 0, -6304, 32155], [0, 0, -3462, 32584], [-228, -184, -1556, 32729], [0, 0, -7423, 31915], [0, 0, -4061, 32514], [-50, 37, -1388, 32738], [0, 0, -7106, 31987], [0, 0, -3911, 32533], [-6, -31, -2635, 32661], [0, 0, -7794, 31827], [0, 0, -4247, 32491]] },
    // 128 pack base right
    HandFit { centre: [0.0515167, 0.0000000, -0.0619400], offset: [0.02449695, 0.03990186, 0.00815355], axes: [-2, 1, -3], mirror: 1,
        joints: [[6283, -5702, -5993, 31077], [0, 0, -11413, 30715], [0, 0, -3504, 32579], [247, 260, 443, 32762], [0, 0, -6306, 32155], [0, 0, -3449, 32585], [-23, -86, -1395, 32737], [0, 0, -7097, 31989], [0, 0, -3833, 32542], [-47, 43, -1461, 32734], [0, 0, -7123, 31983], [0, 0, -3913, 32533], [-3, -27, -2672, 32658], [0, 0, -7811, 31822], [0, 0, -4254, 32490]] },
    // 128 pack level1 left
    HandFit { centre: [0.0515167, 0.0000000, -0.0619400], offset: [0.02493294, 0.04140736, 0.00847804], axes: [-2, 1, -3], mirror: 1,
        joints: [[6507, -5155, -6029, 31119], [0, 0, -11835, 30555], [0, 0, -3596, 32569], [260, 308, 97, 32764], [0, 0, -6479, 32120], [0, 0, -3523, 32577], [12, 28, -1663, 32725], [0, 0, -7295, 31945], [0, 0, -3926, 32531], [-48, 41, -1591, 32728], [0, 0, -7222, 31961], [0, 0, -3948, 32528], [-2, -31, -2931, 32636], [0, 0, -7961, 31785], [0, 0, -4313, 32482]] },
    // 128 pack level1 right
    HandFit { centre: [0.0515167, 0.0000000, -0.0619400], offset: [0.02463141, 0.04004055, 0.00809433], axes: [-2, 1, -3], mirror: 1,
        joints: [[6548, -5151, -6186, 31081], [0, 0, -11615, 30640], [0, 0, -3504, 32579], [237, 250, 32, 32765], [0, 0, -6599, 32096], [0, 0, -3583, 32570], [-19, -78, -1592, 32728], [0, 0, -7194, 31968], [0, 0, -3868, 32538], [-48, 41, -1514, 32732], [0, 0, -7154, 31977], [0, 0, -3925, 32531], [-2, -29, -2819, 32646], [0, 0, -7892, 31802], [0, 0, -4288, 32485]] },
    // 128 pack level2 left
    HandFit { centre: [0.0515167, 0.0000000, -0.0619400], offset: [0.02463374, 0.04020478, 0.00864788], axes: [-2, 1, -3], mirror: 1,
        joints: [[6824, -4610, -6381, 31067], [0, 0, -11886, 30535], [0, 0, -3506, 32579], [230, 249, -347, 32763], [0, 0, -6693, 32076], [0, 0, -3612, 32567], [18, 40, -1836, 32715], [0, 0, -7402, 31920], [0, 0, -3971, 32525], [-48, 41, -1668, 32724], [0, 0, -7261, 31952], [0, 0, -3963, 32526], [8, -13, -3027, 32627], [0, 0, -8003, 31775], [0, 0, -4326, 32480]] },
    // 128 pack level2 right
    HandFit { centre: [0.0515167, 0.0000000, -0.0619400], offset: [0.02554115, 0.03882846, 0.00907227], axes: [-2, 1, -3], mirror: 1,
        joints: [[6746, -4963, -6455, 31014], [0, 0, -11931, 30518], [0, 0, -3519, 32577], [224, 243, -658, 32759], [0, 0, -6730, 32068], [0, 0, -3635, 32565], [16, 23, -2227, 32691], [0, 0, -7039, 32002], [0, 0, -3794, 32547], [-48, 40, -1943, 32709], [0, 0, -7135, 31981], [0, 0, -3908, 32533], [11, -15, -3346, 32596], [0, 0, -8015, 31772], [0, 0, -4332, 32479]] },
    // 128 pack level3 left
    HandFit { centre: [0.0515167, 0.0000000, -0.0619400], offset: [0.02479483, 0.03935668, 0.00958881], axes: [-2, 1, -3], mirror: 1,
        joints: [[7135, -4153, -6605, 31015], [0, 0, -12192, 30414], [0, 0, -3502, 32579], [221, 226, -996, 32750], [0, 0, -6887, 32035], [0, 0, -3692, 32558], [63, 202, -2091, 32700], [0, 0, -7327, 31937], [0, 0, -3935, 32530], [-45, 44, -1922, 32711], [0, 0, -7290, 31946], [0, 0, -3980, 32524], [18, 6, -3289, 32602], [0, 0, -8066, 31759], [0, 0, -4359, 32476]] },
    // 128 pack level3 right
    HandFit { centre: [0.0515167, 0.0000000, -0.0619400], offset: [0.02488083, 0.03794026, 0.00804119], axes: [-2, 1, -3], mirror: 1,
        joints: [[7053, -4237, -6517, 31040], [0, 0, -12140, 30435], [0, 0, -3503, 32579], [218, 230, -1074, 32748], [0, 0, -6935, 32025], [0, 0, -3715, 32556], [7, 14, -2207, 32693], [0, 0, -7299, 31944], [0, 0, -3898, 32534], [138, -157, -1887, 32712], [0, 0, -7335, 31936], [0, 0, -4227, 32493], [19, 8, -3347, 32596], [0, 0, -7999, 31776], [0, 0, -4329, 32480]] },
    // 128 pack sealed left
    HandFit { centre: [0.0515167, 0.0000000, -0.0619400], offset: [0.02457142, 0.04063408, 0.00914484], axes: [-2, 1, -3], mirror: 1,
        joints: [[6360, -5456, -5919, 31119], [0, 0, -11137, 30816], [0, 0, -3521, 32577], [165, 670, 594, 32754], [0, 0, -6517, 32112], [0, 0, -3358, 32594], [3, -30, -1582, 32729], [0, 0, -7269, 31951], [0, 0, -3905, 32534], [-48, 40, -1452, 32735], [0, 0, -7149, 31978], [0, 0, -3926, 32531], [0, -23, -2769, 32650], [0, 0, -7890, 31803], [0, 0, -4278, 32487]] },
    // 128 pack sealed right
    HandFit { centre: [0.0515167, 0.0000000, -0.0619400], offset: [0.02425834, 0.03989522, 0.00794304], axes: [-2, 1, -3], mirror: 1,
        joints: [[6293, -5653, -6006, 31081], [0, 0, -11352, 30738], [0, 0, -3505, 32579], [247, 252, 471, 32762], [0, 0, -6327, 32150], [0, 0, -3460, 32584], [-38, -120, -1340, 32739], [0, 0, -7141, 31979], [0, 0, -3863, 32538], [73, 59, -1543, 32731], [0, 0, -6878, 32037], [0, 0, -3647, 32563], [-3, -26, -2654, 32659], [0, 0, -7819, 31820], [0, 0, -4260, 32489]] },
    // 131 bar base left
    HandFit { centre: [-0.0200000, -0.0160000, 0.0124200], offset: [0.03626408, 0.03531914, 0.02696484], axes: [3, 2, 1], mirror: 1,
        joints: [[-3322, -5495, -341, 32130], [0, 0, -13984, 29633], [0, 0, -15188, 29034], [615, 608, -10002, 31191], [0, 0, -16746, 28164], [0, 0, -8984, 31511], [-13, -7, -10280, 31113], [0, 0, -17491, 27708], [0, 0, -9282, 31425], [-662, -349, -7971, 31774], [0, 0, -17205, 27887], [0, 0, -9417, 31385], [-508, 44, -10851, 30914], [0, 0, -22763, 23569], [0, 0, -12819, 30156]] },
    // 131 bar base right
    HandFit { centre: [-0.0200000, -0.0160000, 0.0124200], offset: [0.03644187, 0.03553640, 0.02198634], axes: [3, 2, 1], mirror: 1,
        joints: [[-4061, -5335, 1259, 32049], [0, 0, -13601, 29811], [0, 0, -15129, 29065], [605, 604, -10033, 31181], [0, 0, -16631, 28233], [0, 0, -8921, 31529], [-12, -7, -10275, 31114], [0, 0, -17418, 27754], [0, 0, -9249, 31435], [-664, -349, -7938, 31782], [0, 0, -17151, 27920], [0, 0, -9395, 31391], [-511, 44, -10842, 30917], [0, 0, -22710, 23621], [0, 0, -12799, 30164]] },
    // 131 bar omni left
    HandFit { centre: [-0.0200000, -0.0160000, 0.0124200], offset: [0.04014209, 0.05223450, 0.03012602], axes: [3, 2, 1], mirror: 1,
        joints: [[716, -7312, 4736, 31580], [0, 0, -11212, 30789], [0, 0, -14828, 29220], [555, 238, -7392, 31917], [0, 0, -13639, 29794], [0, 0, -9063, 31489], [-741, -567, -8418, 31653], [0, 0, -14008, 29622], [0, 0, -9480, 31366], [-1330, -1543, -6947, 31957], [0, 0, -11943, 30513], [0, 0, -10982, 30872], [-617, 190, -9990, 31200], [0, 0, -20782, 25334], [0, 0, -12014, 30485]] },
    // 131 bar omni right
    HandFit { centre: [-0.0200000, -0.0160000, 0.0124200], offset: [0.03353831, 0.02662330, 0.02129318], axes: [3, 2, 1], mirror: 1,
        joints: [[-6115, -5938, 6787, 30902], [0, 0, -14512, 29378], [0, 0, -15090, 29086], [700, 540, -6450, 32114], [0, 0, -13874, 29685], [0, 0, -7580, 31878], [100, -111, -7918, 31796], [0, 0, -14459, 29404], [0, 0, -8560, 31629], [-998, -634, -6654, 32063], [0, 0, -16282, 28435], [0, 0, -8934, 31525], [-683, 28, -10316, 31093], [0, 0, -23345, 22993], [0, 0, -13156, 30010]] },
    // 133 pack base left
    HandFit { centre: [-0.0667878, -0.0003700, -0.0556500], offset: [0.02799615, 0.03500898, -0.00964636], axes: [2, 1, 3], mirror: 1,
        joints: [[6817, -7430, -4837, 30800], [0, 0, -12045, 30473], [0, 0, -3458, 32584], [159, 166, 104, 32766], [0, 0, -6573, 32101], [0, 0, -3579, 32571], [-1, -9, -600, 32762], [0, 0, -6751, 32064], [0, 0, -3694, 32558], [-95, -172, -532, 32762], [0, 0, -6737, 32067], [0, 0, -3756, 32551], [-169, -478, -3089, 32617], [0, 0, -8110, 31747], [0, 0, -4379, 32473]] },
    // 133 pack base right
    HandFit { centre: [-0.0667878, -0.0003700, -0.0556500], offset: [0.02787032, 0.03409537, -0.01046123], axes: [2, 1, 3], mirror: 1,
        joints: [[6977, -7275, -5023, 30771], [0, 0, -12175, 30421], [0, 0, -3483, 32581], [159, 177, 245, 32765], [0, 0, -6497, 32116], [0, 0, -3548, 32574], [-1, -10, -456, 32764], [0, 0, -6683, 32078], [0, 0, -3667, 32561], [-102, -194, -259, 32765], [0, 0, -6627, 32090], [0, 0, -3712, 32556], [-188, -538, -3433, 32582], [0, 0, -8353, 31684], [0, 0, -4486, 32458]] },
    // 133 pack bitten left
    HandFit { centre: [-0.0667878, -0.0003700, -0.0556500], offset: [0.02710332, 0.03944988, -0.01034028], axes: [2, 1, 3], mirror: 1,
        joints: [[7227, -6838, -5146, 30793], [0, 0, -12149, 30431], [0, 0, -3454, 32584], [146, 162, -686, 32759], [0, 0, -6847, 32044], [0, 0, -3641, 32564], [-21, -43, -2304, 32686], [0, 0, -7756, 31836], [0, 0, -3809, 32545], [-77, -217, -672, 32759], [0, 0, -6461, 32124], [0, 0, -3546, 32575], [-162, -452, -2998, 32626], [0, 0, -7998, 31776], [0, 0, -4336, 32479]] },
    // 133 pack bitten right
    HandFit { centre: [-0.0667878, -0.0003700, -0.0556500], offset: [0.02394458, 0.01890170, -0.00875414], axes: [2, 1, 3], mirror: 1,
        joints: [[8326, -1875, -5106, 31221], [0, 0, -8725, 31584], [0, 0, -4792, 32415], [178, 224, 823, 32755], [0, 0, -6127, 32189], [0, 0, -3464, 32583], [5, -15, 31, 32767], [0, 0, -6530, 32110], [0, 0, -3682, 32559], [-153, -256, 362, 32764], [0, 0, -6754, 32063], [0, 0, -3873, 32537], [1110, 731, -5913, 32202], [0, 0, -10467, 31050], [0, 0, -5570, 32290]] },
    // 133 pack sealed left
    HandFit { centre: [-0.0667878, -0.0003700, -0.0556500], offset: [0.02830777, 0.03487962, -0.00983330], axes: [2, 1, 3], mirror: 1,
        joints: [[6803, -7482, -4829, 30791], [0, 0, -12001, 30490], [0, 0, -3440, 32586], [162, 167, 317, 32765], [0, 0, -6481, 32120], [0, 0, -3542, 32575], [-2, -14, -282, 32766], [0, 0, -6609, 32094], [0, 0, -3637, 32565], [-103, -182, -185, 32766], [0, 0, -6568, 32102], [0, 0, -3685, 32559], [-172, -494, -3088, 32617], [0, 0, -8104, 31749], [0, 0, -4375, 32474]] },
    // 133 pack sealed right
    HandFit { centre: [-0.0667878, -0.0003700, -0.0556500], offset: [0.03109851, 0.04727848, -0.00839805], axes: [2, 1, 3], mirror: 1,
        joints: [[5395, -7477, -196, 31442], [0, 0, -14175, 29542], [0, 0, -3405, 32590], [151, 148, -82, 32766], [0, 0, -6567, 32102], [0, 0, -3570, 32572], [-2, -11, -664, 32760], [0, 0, -6808, 32052], [0, 0, -3718, 32555], [-25, -220, -719, 32758], [0, 0, -6811, 32051], [0, 0, -3698, 32558], [-164, -471, -3073, 32619], [0, 0, -8099, 31750], [0, 0, -4382, 32473]] },
    // 134 pack base left
    HandFit { centre: [-0.0667878, -0.0003700, -0.0561900], offset: [0.02793464, 0.03504900, -0.00822357], axes: [2, 1, 3], mirror: 1,
        joints: [[6784, -7400, -4893, 30805], [0, 0, -12037, 30476], [0, 0, -3356, 32595], [158, 167, 100, 32766], [0, 0, -6546, 32106], [0, 0, -3567, 32572], [-1, -9, -602, 32761], [0, 0, -6728, 32069], [0, 0, -3683, 32559], [-83, -159, -529, 32762], [0, 0, -6718, 32071], [0, 0, -3748, 32552], [-134, -400, -2891, 32637], [0, 0, -8014, 31772], [0, 0, -4342, 32478]] },
    // 134 pack base right
    HandFit { centre: [-0.0667878, -0.0003700, -0.0561900], offset: [0.02773262, 0.03470962, -0.00968787], axes: [2, 1, 3], mirror: 1,
        joints: [[6910, -7272, -5103, 30773], [0, 0, -12225, 30401], [0, 0, -3333, 32597], [159, 179, 233, 32765], [0, 0, -6486, 32119], [0, 0, -3539, 32575], [-1, -10, -428, 32764], [0, 0, -6641, 32087], [0, 0, -3650, 32563], [-92, -184, -330, 32765], [0, 0, -6617, 32092], [0, 0, -3697, 32558], [-162, -517, -3744, 32548], [0, 0, -8412, 31669], [0, 0, -4490, 32458]] },
    // 134 pack bitten left
    HandFit { centre: [-0.0667878, -0.0003700, -0.0561900], offset: [0.02664478, 0.03978663, -0.00689270], axes: [2, 1, 3], mirror: 1,
        joints: [[7214, -6681, -5253, 30812], [0, 0, -12162, 30426], [0, 0, -3356, 32595], [44, 256, -873, 32754], [0, 0, -6048, 32204], [0, 0, -3035, 32626], [-422, 108, -2346, 32680], [0, 0, -7273, 31950], [0, 0, -3973, 32525], [45, -147, -419, 32764], [0, 0, -6489, 32118], [0, 0, -3891, 32535], [-139, -418, -3040, 32623], [0, 0, -8075, 31756], [0, 0, -4342, 32478]] },
    // 134 pack bitten right
    HandFit { centre: [-0.0667878, -0.0003700, -0.0561900], offset: [0.02527967, 0.01962394, -0.00116453], axes: [2, 1, 3], mirror: 1,
        joints: [[9484, -2099, -6318, 30650], [0, 0, -7631, 31866], [0, 0, -1931, 32710], [167, 183, 663, 32759], [0, 0, -6387, 32138], [0, 0, -3540, 32575], [-3, -10, -47, 32767], [0, 0, -6694, 32076], [0, 0, -3733, 32554], [-135, -249, 172, 32765], [0, 0, -6953, 32021], [0, 0, -3924, 32531], [1025, -1183, -5536, 32258], [0, 0, -10878, 30909], [0, 0, -6268, 32162]] },
    // 134 pack sealed left
    HandFit { centre: [-0.0667878, -0.0003700, -0.0561900], offset: [0.02828590, 0.03483930, -0.00802006], axes: [2, 1, 3], mirror: 1,
        joints: [[6752, -7475, -4867, 30798], [0, 0, -11995, 30493], [0, 0, -3338, 32597], [190, 254, 355, 32764], [0, 0, -6425, 32131], [0, 0, -3513, 32578], [-4, -18, -316, 32765], [0, 0, -6597, 32096], [0, 0, -3630, 32565], [-90, -169, -210, 32766], [0, 0, -6564, 32103], [0, 0, -3683, 32559], [-139, -423, -2928, 32633], [0, 0, -8038, 31766], [0, 0, -4352, 32477]] },
    // 134 pack sealed right
    HandFit { centre: [-0.0667878, -0.0003700, -0.0561900], offset: [0.03315958, 0.04726668, -0.00744168], axes: [2, 1, 3], mirror: 1,
        joints: [[4973, -8674, -1640, 31161], [0, 0, -15238, 29008], [0, 0, -3649, 32563], [130, 154, -461, 32763], [0, 0, -6673, 32080], [0, 0, -3612, 32567], [0, -7, -980, 32752], [0, 0, -6927, 32026], [0, 0, -3769, 32549], [-67, -131, -997, 32751], [0, 0, -6996, 32012], [0, 0, -3859, 32539], [-154, -471, -3624, 32562], [0, 0, -8447, 31659], [0, 0, -4516, 32454]] },
    // 135 bar base left
    HandFit { centre: [-0.0425000, 0.0000000, 0.0210000], offset: [0.01939652, 0.02551872, 0.02108471], axes: [3, 1, -2], mirror: 2,
        joints: [[8094, -8369, -12708, 27868], [0, 0, -13130, 30021], [0, 0, -14755, 29257], [6262, 1049, -22716, 22746], [0, 0, -16941, 28048], [0, 0, -7113, 31986], [6318, -170, -18438, 26339], [0, 0, -22666, 23662], [0, 0, -11195, 30795], [4477, 1276, -10505, 30686], [0, 0, -24382, 21891], [0, 0, -13102, 30034], [702, 515, -7514, 31882], [0, 0, -25159, 20993], [0, 0, -11849, 30550]] },
    // 135 bar base right
    HandFit { centre: [-0.0425000, 0.0000000, 0.0210000], offset: [0.02500227, 0.02357638, 0.02049483], axes: [3, 1, -2], mirror: 2,
        joints: [[2123, -6268, -11905, 29802], [0, 0, -8922, 31529], [0, 0, -16033, 28577], [5977, 907, -21155, 24282], [0, 0, -16235, 28463], [0, 0, -7333, 31936], [6079, -538, -17373, 27104], [0, 0, -21159, 25020], [0, 0, -10816, 30930], [3998, 390, -8872, 31286], [0, 0, -24297, 21985], [0, 0, -13496, 29858], [733, 883, -11006, 30842], [0, 0, -24158, 22137], [0, 0, -10959, 30880]] },
    // 135 bar stick left
    HandFit { centre: [-0.0425000, 0.0000000, 0.0210000], offset: [0.02060821, 0.02464272, 0.01961878], axes: [3, 1, -2], mirror: 2,
        joints: [[7911, -7285, -13117, 28035], [0, 0, -12867, 30135], [0, 0, -13427, 29890], [6565, 985, -22129, 23236], [0, 0, -17057, 27977], [0, 0, -7151, 31977], [6001, -83, -18634, 26276], [0, 0, -22244, 24060], [0, 0, -10918, 30894], [3249, 633, -10971, 30698], [0, 0, -24123, 22176], [0, 0, -13129, 30022], [732, 564, -7913, 31784], [0, 0, -25221, 20918], [0, 0, -12003, 30489]] },
    // 135 bar stick right
    HandFit { centre: [-0.0425000, 0.0000000, 0.0210000], offset: [0.02684511, 0.02403260, 0.02077922], axes: [3, 1, -2], mirror: 2,
        joints: [[2842, -8818, -8720, 30196], [0, 0, -6679, 32079], [0, 0, -15261, 28996], [5940, 600, -21020, 24417], [0, 0, -15611, 28809], [0, 0, -7340, 31934], [5688, -475, -18329, 26555], [0, 0, -20216, 25788], [0, 0, -10718, 30964], [3834, 839, -10942, 30636], [0, 0, -22705, 23626], [0, 0, -12487, 30294], [1498, 684, -10995, 30823], [0, 0, -23742, 22583], [0, 0, -10923, 30893]] },
    // 136 pack base left
    HandFit { centre: [-0.0268796, -0.0013600, -0.0729200], offset: [0.03201443, 0.02417896, 0.01400798], axes: [2, 1, 3], mirror: 1,
        joints: [[6040, -8247, 3547, 30929], [0, 0, -13731, 29751], [0, 0, -6541, 32108], [1049, 122, -2791, 32631], [0, 0, -11091, 30833], [0, 0, -6620, 32091], [679, -100, -4614, 32433], [0, 0, -10910, 30897], [0, 0, -5937, 32225], [-478, -1377, -5114, 32333], [0, 0, -5424, 32315], [0, 0, -7180, 31971], [-52, 950, -5950, 32208], [0, 0, -9103, 31477], [0, 0, -4537, 32451]] },
    // 136 pack base right
    HandFit { centre: [-0.0268796, -0.0013600, -0.0729200], offset: [0.03078124, 0.02398356, 0.01148288], axes: [2, 1, 3], mirror: 1,
        joints: [[7096, -7565, 3214, 30916], [0, 0, -11044, 30850], [0, 0, -8128, 31743], [24, 262, -4394, 32470], [0, 0, -7990, 31778], [0, 0, -9880, 31242], [220, -481, -6593, 32093], [0, 0, -8796, 31564], [0, 0, -5888, 32234], [294, -2149, -2023, 32632], [0, 0, -10725, 30962], [0, 0, -9591, 31332], [545, 1837, -6040, 32149], [0, 0, -9347, 31406], [0, 0, -4750, 32421]] },
    // 137 pack base left
    HandFit { centre: [-0.0268796, -0.0013600, -0.0729200], offset: [0.03246428, 0.02000206, 0.01866994], axes: [2, 1, 3], mirror: 1,
        joints: [[5306, -9055, 5882, 30479], [0, 0, -13135, 30019], [0, 0, -6066, 32201], [-963, 176, -6105, 32178], [0, 0, -6546, 32107], [0, 0, -9095, 31479], [25, -397, -4834, 32406], [0, 0, -12283, 30377], [0, 0, -6687, 32077], [170, -1464, -4714, 32393], [0, 0, -6703, 32074], [0, 0, -10958, 30881], [-192, 625, -7013, 32001], [0, 0, -9726, 31290], [0, 0, -4711, 32427]] },
    // 137 pack base right
    HandFit { centre: [-0.0268796, -0.0013600, -0.0729200], offset: [0.02539665, 0.02406425, 0.01115669], axes: [2, 1, 3], mirror: 1,
        joints: [[7178, -6712, 4914, 30870], [0, 0, -13483, 29864], [0, 0, -5796, 32250], [385, -52, -3471, 32580], [0, 0, -9190, 31452], [0, 0, -8729, 31583], [338, -522, -4826, 32404], [0, 0, -11131, 30818], [0, 0, -6266, 32162], [-123, -1837, -4108, 32456], [0, 0, -6734, 32068], [0, 0, -8388, 31675], [634, 1727, -5462, 32256], [0, 0, -8887, 31539], [0, 0, -4585, 32445]] },
    // 138 pack base left
    HandFit { centre: [-0.0268796, -0.0013800, -0.0729200], offset: [0.03412407, 0.02648113, 0.01018263], axes: [2, 1, 3], mirror: 1,
        joints: [[6714, -8197, 923, 30993], [0, 0, -12350, 30350], [0, 0, -7313, 31940], [281, -331, -2571, 32663], [0, 0, -10857, 30916], [0, 0, -6036, 32206], [218, -367, -4032, 32515], [0, 0, -11124, 30821], [0, 0, -6409, 32134], [-898, 277, -4547, 32436], [0, 0, -2464, 32674], [0, 0, -14955, 29155], [27, 2264, -4725, 32345], [0, 0, -10434, 31061], [0, 0, -6008, 32211]] },
    // 138 pack base right
    HandFit { centre: [-0.0268796, -0.0013800, -0.0729200], offset: [0.03159364, 0.02999603, 0.01229707], axes: [2, 1, 3], mirror: 1,
        joints: [[7726, -9145, -2190, 30423], [0, 0, -12063, 30466], [0, 0, -7545, 31887], [246, 47, -1677, 32723], [0, 0, -11349, 30739], [0, 0, -6364, 32143], [-28, 271, -4084, 32510], [0, 0, -10536, 31027], [0, 0, -6071, 32200], [-153, -671, -3387, 32584], [0, 0, -7576, 31879], [0, 0, -6276, 32160], [-303, 1827, -6142, 32133], [0, 0, -9090, 31481], [0, 0, -4802, 32413]] },
    // 139 pack base left
    HandFit { centre: [-0.0268796, -0.0013800, -0.0729200], offset: [0.03730491, 0.01129262, 0.01168633], axes: [2, 1, 3], mirror: 1,
        joints: [[3828, -7083, 8837, 30508], [0, 0, -5168, 32357], [0, 0, -1334, 32740], [158, 104, -4831, 32408], [0, 0, -13870, 29687], [0, 0, -6617, 32092], [433, -423, -7679, 31849], [0, 0, -11989, 30495], [0, 0, -6435, 32129], [483, -1138, -8294, 31676], [0, 0, -5729, 32262], [0, 0, -7194, 31968], [1066, 2628, -7449, 31783], [0, 0, -9665, 31309], [0, 0, -4582, 32445]] },
    // 139 pack base right
    HandFit { centre: [-0.0268796, -0.0013800, -0.0729200], offset: [0.02966412, 0.02512622, 0.01016703], axes: [2, 1, 3], mirror: 1,
        joints: [[5432, -9686, 2877, 30693], [0, 0, -13654, 29787], [0, 0, -7797, 31826], [-294, 199, -3862, 32537], [0, 0, -8393, 31674], [0, 0, -9231, 31440], [-15, -436, -5270, 32338], [0, 0, -10275, 31114], [0, 0, -6627, 32090], [233, -1512, -2464, 32638], [0, 0, -9253, 31433], [0, 0, -9688, 31302], [-103, 2564, -5577, 32187], [0, 0, -9224, 31442], [0, 0, -5028, 32379]] },
    // 140 bar base left
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04866107, 0.03165294, 0.00846804], axes: [3, 2, 1], mirror: 1,
        joints: [[-8408, -6897, 3119, 30752], [0, 0, -10820, 30929], [0, 0, -10033, 31193], [-860, 209, -8137, 31728], [0, 0, -17237, 27867], [0, 0, -9378, 31396], [-260, 104, -8535, 31635], [0, 0, -17583, 27650], [0, 0, -9650, 31314], [-661, -168, -6141, 32179], [0, 0, -17609, 27633], [0, 0, -10413, 31068], [-1341, -307, -9756, 31251], [0, 0, -20329, 25699], [0, 0, -11823, 30560]] },
    // 140 bar base right
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04969210, 0.02482167, 0.00728044], axes: [3, 2, 1], mirror: 1,
        joints: [[-8457, -7666, 9354, 29256], [0, 0, -12119, 30443], [0, 0, -11870, 30542], [151, 179, -9829, 31257], [0, 0, -17435, 27743], [0, 0, -9217, 31444], [-651, -605, -9607, 31314], [0, 0, -18335, 27157], [0, 0, -9999, 31204], [-1031, -232, -8236, 31697], [0, 0, -17894, 27450], [0, 0, -9078, 31484], [-676, -107, -14115, 29563], [0, 0, -20860, 25269], [0, 0, -8750, 31577]] },
    // 140 bar sealed left
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04616388, 0.03265566, 0.00301750], axes: [3, 2, 1], mirror: 1,
        joints: [[-4476, -9215, 951, 31110], [0, 0, -14148, 29555], [0, 0, -11945, 30512], [-101, -47, -8309, 31696], [0, 0, -16792, 28137], [0, 0, -8937, 31525], [35, 33, -8539, 31635], [0, 0, -17399, 27766], [0, 0, -9315, 31415], [-1008, -343, -6591, 32080], [0, 0, -17267, 27848], [0, 0, -9431, 31380], [-1012, -217, -10422, 31048], [0, 0, -21409, 24806], [0, 0, -11750, 30588]] },
    // 140 bar sealed right
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04581840, 0.03314209, 0.00293041], axes: [3, 2, 1], mirror: 1,
        joints: [[-4422, -9236, 1026, 31109], [0, 0, -14339, 29463], [0, 0, -12125, 30441], [-128, -60, -8181, 31729], [0, 0, -16806, 28129], [0, 0, -8929, 31527], [86, 44, -8555, 31630], [0, 0, -17481, 27714], [0, 0, -9334, 31409], [-993, -320, -6366, 32126], [0, 0, -17252, 27857], [0, 0, -9432, 31380], [-1085, -232, -10436, 31041], [0, 0, -21663, 24585], [0, 0, -11923, 30521]] },
    // 141 bar base left
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.05212806, 0.03502806, -0.00577555], axes: [3, 2, 1], mirror: 1,
        joints: [[-6739, -6444, 3437, 31224], [0, 0, -11790, 30573], [0, 0, -12243, 30394], [193, 64, -8477, 31651], [0, 0, -15246, 29004], [0, 0, -8652, 31604], [-137, -414, -9036, 31494], [0, 0, -16095, 28541], [0, 0, -9005, 31505], [-1114, -540, -7270, 31926], [0, 0, -15586, 28823], [0, 0, -9319, 31414], [-936, -193, -10086, 31161], [0, 0, -19308, 26474], [0, 0, -10903, 30900]] },
    // 141 bar base right
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04756851, 0.03488631, 0.00714566], axes: [3, 2, 1], mirror: 1,
        joints: [[-4833, -7265, 2309, 31499], [0, 0, -12814, 30157], [0, 0, -10019, 31198], [135, -147, -8242, 31713], [0, 0, -16134, 28520], [0, 0, -8817, 31558], [-579, -486, -9102, 31468], [0, 0, -16352, 28395], [0, 0, -8791, 31566], [-921, -446, -6471, 32105], [0, 0, -16670, 28210], [0, 0, -9100, 31478], [-1017, -265, -10364, 31067], [0, 0, -20944, 25200], [0, 0, -11774, 30579]] },
    // 141 bar sealed left
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04624228, 0.03209808, 0.00203010], axes: [3, 2, 1], mirror: 1,
        joints: [[-4452, -9295, 1365, 31074], [0, 0, -13909, 29669], [0, 0, -11130, 30819], [87, -163, -8874, 31542], [0, 0, -16360, 28391], [0, 0, -8653, 31604], [-467, -557, -9523, 31344], [0, 0, -16813, 28125], [0, 0, -8693, 31593], [-986, -386, -7119, 31967], [0, 0, -16864, 28094], [0, 0, -9039, 31496], [-1038, -194, -10688, 30957], [0, 0, -21342, 24864], [0, 0, -11715, 30601]] },
    // 141 bar sealed right
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04598863, 0.03308984, 0.00389201], axes: [3, 2, 1], mirror: 1,
        joints: [[-4044, -9365, 907, 31125], [0, 0, -14262, 29500], [0, 0, -12018, 30484], [89, -163, -8565, 31627], [0, 0, -16380, 28379], [0, 0, -8667, 31600], [-237, -399, -9247, 31432], [0, 0, -16889, 28079], [0, 0, -8744, 31579], [-1036, -423, -6775, 32039], [0, 0, -16918, 28062], [0, 0, -9091, 31481], [-1067, -211, -10823, 30909], [0, 0, -21605, 24636], [0, 0, -11852, 30548]] },
    // 142 bar base left
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04663820, 0.03384145, 0.00599072], axes: [3, 2, 1], mirror: 1,
        joints: [[-6118, -8167, 2899, 31002], [0, 0, -11800, 30569], [0, 0, -11865, 30544], [276, -78, -8960, 31517], [0, 0, -15578, 28827], [0, 0, -8959, 31519], [-894, -328, -9116, 31459], [0, 0, -16354, 28394], [0, 0, -9738, 31287], [-1161, -581, -6429, 32104], [0, 0, -16920, 28061], [0, 0, -9674, 31306], [-1191, -327, -10434, 31037], [0, 0, -21104, 25066], [0, 0, -12064, 30465]] },
    // 142 bar base right
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.05215925, 0.03349678, 0.00143634], axes: [3, 2, 1], mirror: 1,
        joints: [[-4317, -7751, 4062, 31281], [0, 0, -13908, 29669], [0, 0, -14469, 29399], [181, -73, -9037, 31496], [0, 0, -15698, 28762], [0, 0, -8370, 31680], [-450, -11, -9331, 31407], [0, 0, -16219, 28472], [0, 0, -9049, 31493], [-1162, -534, -6983, 31989], [0, 0, -16441, 28344], [0, 0, -9448, 31375], [-629, -134, -10674, 30973], [0, 0, -19448, 26372], [0, 0, -11027, 30856]] },
    // 142 bar sealed left
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04577940, 0.03271400, 0.00289604], axes: [3, 2, 1], mirror: 1,
        joints: [[-4090, -9324, 1239, 31120], [0, 0, -14068, 29594], [0, 0, -11630, 30633], [270, -6, -8948, 31520], [0, 0, -16064, 28559], [0, 0, -8689, 31594], [-460, -200, -8897, 31532], [0, 0, -17185, 27899], [0, 0, -9153, 31463], [-1010, -421, -6673, 32062], [0, 0, -17197, 27892], [0, 0, -9382, 31395], [-1021, -214, -10528, 31012], [0, 0, -21546, 24687], [0, 0, -11831, 30557]] },
    // 142 bar sealed right
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04582662, 0.03269110, 0.00261361], axes: [3, 2, 1], mirror: 1,
        joints: [[-4090, -9541, 1348, 31050], [0, 0, -14318, 29473], [0, 0, -12064, 30465], [273, -10, -8861, 31545], [0, 0, -16143, 28515], [0, 0, -8717, 31586], [-372, -156, -8890, 31535], [0, 0, -17290, 27834], [0, 0, -9202, 31448], [-969, -380, -6561, 32086], [0, 0, -17193, 27894], [0, 0, -9387, 31394], [-1055, -221, -10541, 31007], [0, 0, -21644, 24601], [0, 0, -11908, 30527]] },
    // 143 bar base left
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04669256, 0.03466947, 0.00641659], axes: [3, 2, 1], mirror: 1,
        joints: [[-4028, -8616, 1773, 31306], [0, 0, -7279, 31948], [0, 0, -11347, 30740], [207, -21, -7685, 31852], [0, 0, -16709, 28187], [0, 0, -9336, 31409], [40, 9, -8268, 31707], [0, 0, -17244, 27863], [0, 0, -9208, 31447], [-1232, -504, -5616, 32255], [0, 0, -17307, 27823], [0, 0, -10491, 31042], [-1090, -225, -9595, 31311], [0, 0, -21446, 24774], [0, 0, -11825, 30559]] },
    // 143 bar base right
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04887232, 0.03763597, 0.00305297], axes: [3, 2, 1], mirror: 1,
        joints: [[-4635, -6587, 2415, 31670], [0, 0, -11916, 30524], [0, 0, -10725, 30962], [-502, -207, -7615, 31865], [0, 0, -15934, 28632], [0, 0, -8939, 31524], [-495, -385, -8285, 31696], [0, 0, -16419, 28357], [0, 0, -9043, 31494], [-1442, -760, -6449, 32085], [0, 0, -15833, 28688], [0, 0, -9434, 31380], [-860, -228, -9751, 31270], [0, 0, -20724, 25381], [0, 0, -11593, 30648]] },
    // 143 bar sealed left
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04618539, 0.03263947, 0.00283879], axes: [3, 2, 1], mirror: 1,
        joints: [[-4033, -9437, 947, 31104], [0, 0, -14063, 29596], [0, 0, -11813, 30563], [-158, -64, -8490, 31648], [0, 0, -16612, 28244], [0, 0, -8772, 31571], [26, -7, -8539, 31635], [0, 0, -17428, 27748], [0, 0, -9253, 31433], [-939, -366, -6560, 32088], [0, 0, -17293, 27832], [0, 0, -9426, 31382], [-987, -209, -10373, 31065], [0, 0, -21411, 24804], [0, 0, -11744, 30590]] },
    // 143 bar sealed right
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04579681, 0.03301151, 0.00239779], axes: [3, 2, 1], mirror: 1,
        joints: [[-4087, -9413, 1152, 31097], [0, 0, -14279, 29492], [0, 0, -11968, 30503], [-207, -88, -8422, 31665], [0, 0, -16633, 28231], [0, 0, -8756, 31575], [40, 11, -8579, 31624], [0, 0, -17512, 27695], [0, 0, -9274, 31427], [-934, -348, -6348, 32131], [0, 0, -17308, 27823], [0, 0, -9437, 31379], [-1050, -222, -10396, 31056], [0, 0, -21681, 24569], [0, 0, -11925, 30520]] },
    // 144 bar base left
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04911563, 0.03218185, 0.00190178], axes: [3, 2, 1], mirror: 1,
        joints: [[-8502, -8325, 1701, 30483], [0, 0, -15513, 28862], [0, 0, -6176, 32180], [203, -6, -8826, 31555], [0, 0, -15914, 28643], [0, 0, -8653, 31604], [48, 3, -8800, 31563], [0, 0, -17169, 27909], [0, 0, -9238, 31438], [-926, -483, -6818, 32033], [0, 0, -17142, 27926], [0, 0, -9600, 31329], [-1168, -396, -10662, 30959], [0, 0, -20252, 25759], [0, 0, -11076, 30838]] },
    // 144 bar base right
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.05170347, 0.03254711, 0.00367762], axes: [3, 2, 1], mirror: 1,
        joints: [[-8579, -6920, 3150, 30696], [0, 0, -14860, 29203], [0, 0, -10920, 30894], [-255, -467, -8863, 31541], [0, 0, -15827, 28691], [0, 0, -9391, 31392], [-33, 31, -9014, 31503], [0, 0, -16775, 28147], [0, 0, -9325, 31412], [-1122, -456, -7133, 31958], [0, 0, -16660, 28216], [0, 0, -9323, 31413], [-645, -272, -11214, 30780], [0, 0, -19550, 26296], [0, 0, -10993, 30868]] },
    // 144 bar sealed left
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04642542, 0.03217778, 0.00281746], axes: [3, 2, 1], mirror: 1,
        joints: [[-4954, -9078, 1151, 31071], [0, 0, -14000, 29625], [0, 0, -11380, 30727], [-126, -56, -8556, 31630], [0, 0, -16660, 28216], [0, 0, -8859, 31547], [88, 49, -8768, 31572], [0, 0, -17266, 27849], [0, 0, -9233, 31439], [-1025, -401, -6777, 32040], [0, 0, -17227, 27873], [0, 0, -9400, 31390], [-998, -210, -10563, 31001], [0, 0, -21279, 24918], [0, 0, -11695, 30609]] },
    // 144 bar sealed right
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04676721, 0.03207426, 0.00196093], axes: [3, 2, 1], mirror: 1,
        joints: [[-5044, -9123, 1271, 31039], [0, 0, -14182, 29539], [0, 0, -11973, 30501], [-144, -59, -8487, 31648], [0, 0, -16702, 28191], [0, 0, -8866, 31545], [110, 48, -8867, 31544], [0, 0, -17342, 27802], [0, 0, -9242, 31437], [-989, -379, -6714, 32054], [0, 0, -17220, 27877], [0, 0, -9395, 31391], [-1028, -216, -10551, 31004], [0, 0, -21471, 24752], [0, 0, -11800, 30568]] },
    // 146 palm base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0146500], offset: [0.03522345, 0.03903695, -0.00412841], axes: [2, -3, 1], mirror: 1,
        joints: [[3429, -3127, -511, 32433], [0, 0, -5853, 32240], [0, 0, -1708, 32722], [182, -282, -2575, 32664], [0, 0, -5692, 32269], [0, 0, -2653, 32659], [41, 143, -2604, 32663], [0, 0, -5690, 32269], [0, 0, -2661, 32659], [-14, 256, -2108, 32698], [0, 0, -5315, 32333], [0, 0, -2544, 32668], [-52, 825, -1788, 32708], [0, 0, -5083, 32370], [0, 0, -2481, 32673]] },
    // 146 palm base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0146500], offset: [0.03529417, 0.03899480, -0.00461665], axes: [2, -3, 1], mirror: 1,
        joints: [[3408, -3121, -457, 32436], [0, 0, -5867, 32237], [0, 0, -1708, 32722], [182, -282, -2575, 32664], [0, 0, -5692, 32269], [0, 0, -2653, 32659], [41, 143, -2604, 32663], [0, 0, -5690, 32269], [0, 0, -2661, 32659], [-14, 256, -2108, 32698], [0, 0, -5315, 32333], [0, 0, -2544, 32668], [-52, 825, -1788, 32708], [0, 0, -5083, 32370], [0, 0, -2481, 32673]] },
    // 147 bar base left
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03959160, 0.03970907, 0.00272981], axes: [3, 2, 1], mirror: 1,
        joints: [[-4126, -5069, 2861, 31981], [0, 0, -12546, 30270], [0, 0, -12832, 30150], [63, 70, -7048, 32000], [0, 0, -15281, 28986], [0, 0, -8251, 31711], [-127, -71, -7699, 31849], [0, 0, -16463, 28331], [0, 0, -8850, 31549], [-1472, -727, -5588, 32245], [0, 0, -15894, 28654], [0, 0, -8766, 31573], [-1651, -364, -9537, 31303], [0, 0, -22693, 23637], [0, 0, -12616, 30241]] },
    // 147 bar base right
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03712655, 0.04318197, 0.00871169], axes: [3, 2, 1], mirror: 1,
        joints: [[-65, -6903, 1560, 31994], [0, 0, -11056, 30845], [0, 0, -12097, 30452], [19, -32, -6762, 32062], [0, 0, -15102, 29079], [0, 0, -8213, 31721], [-179, -114, -7174, 31971], [0, 0, -16209, 28477], [0, 0, -8766, 31573], [-1340, -37, -3857, 32512], [0, 0, -15968, 28613], [0, 0, -10127, 31163], [-1823, -385, -9496, 31305], [0, 0, -23637, 22693], [0, 0, -13115, 30028]] },
    // 147 bar sealed left
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03794254, 0.03766578, 0.00109512], axes: [3, 2, 1], mirror: 1,
        joints: [[-1897, -7466, 2351, 31762], [0, 0, -13806, 29717], [0, 0, -14444, 29412], [11, 18, -7579, 31879], [0, 0, -15939, 28629], [0, 0, -8548, 31632], [-147, -82, -7986, 31778], [0, 0, -16799, 28133], [0, 0, -8990, 31510], [-1396, -628, -5562, 32255], [0, 0, -16507, 28305], [0, 0, -9033, 31497], [-1772, -388, -9764, 31226], [0, 0, -23231, 23109], [0, 0, -12930, 30108]] },
    // 147 bar sealed right
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03813343, 0.03806759, 0.00095362], axes: [3, 2, 1], mirror: 1,
        joints: [[-1899, -7522, 2299, 31752], [0, 0, -13827, 29707], [0, 0, -14455, 29406], [-12, 2, -7559, 31883], [0, 0, -15934, 28632], [0, 0, -8540, 31635], [-119, -59, -8003, 31774], [0, 0, -16850, 28103], [0, 0, -9012, 31503], [-1397, -609, -5523, 32262], [0, 0, -16467, 28328], [0, 0, -9021, 31501], [-1765, -386, -9735, 31235], [0, 0, -23186, 23153], [0, 0, -12904, 30119]] },
    // 149 pack base left
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03122616, 0.03698536, -0.00374314], axes: [2, 1, 3], mirror: 1,
        joints: [[6681, -8293, -6128, 30376], [0, 0, -9689, 31302], [0, 0, -2801, 32647], [275, 228, 507, 32761], [0, 0, -6872, 32038], [0, 0, -3721, 32555], [-1, -5, -317, 32765], [0, 0, -6873, 32038], [0, 0, -3762, 32550], [-89, -163, -471, 32763], [0, 0, -6782, 32058], [0, 0, -3768, 32550], [-32, -99, -2969, 32632], [0, 0, -8003, 31775], [0, 0, -4317, 32481]] },
    // 149 pack base right
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03138513, 0.03627672, -0.00419993], axes: [2, 1, 3], mirror: 1,
        joints: [[6301, -8310, -5632, 30548], [0, 0, -10109, 31169], [0, 0, -2853, 32643], [271, 229, 448, 32762], [0, 0, -6880, 32036], [0, 0, -3719, 32555], [-1, -2, -473, 32764], [0, 0, -6961, 32019], [0, 0, -3797, 32546], [-89, -163, -497, 32763], [0, 0, -6786, 32057], [0, 0, -3770, 32549], [-51, -145, -2762, 32650], [0, 0, -7904, 31799], [0, 0, -4278, 32487]] },
    // 149 pack gummy1 left
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03108336, 0.03761859, -0.00349460], axes: [2, 1, 3], mirror: 1,
        joints: [[6780, -8289, -6299, 30320], [0, 0, -10176, 31147], [0, 0, -2823, 32645], [274, 226, 418, 32762], [0, 0, -6957, 32020], [0, 0, -3752, 32551], [-4, -6, -403, 32765], [0, 0, -6952, 32021], [0, 0, -3806, 32545], [-88, -162, -549, 32762], [0, 0, -6842, 32045], [0, 0, -3788, 32547], [-30, -97, -3070, 32623], [0, 0, -8059, 31761], [0, 0, -4339, 32478]] },
    // 149 pack gummy1 right
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03077774, 0.03643318, -0.00408425], axes: [2, 1, 3], mirror: 1,
        joints: [[6603, -8084, -5838, 30506], [0, 0, -9906, 31234], [0, 0, -2819, 32645], [271, 229, 461, 32762], [0, 0, -6891, 32034], [0, 0, -3725, 32555], [-1, -1, -451, 32764], [0, 0, -6954, 32021], [0, 0, -3794, 32547], [-88, -162, -470, 32763], [0, 0, -6784, 32057], [0, 0, -3769, 32549], [-20, -70, -2807, 32646], [0, 0, -7918, 31796], [0, 0, -4281, 32486]] },
    // 149 pack gummy2 left
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03070716, 0.03661475, -0.00342521], axes: [2, 1, 3], mirror: 1,
        joints: [[6810, -8307, -6301, 30308], [0, 0, -10211, 31135], [0, 0, -2808, 32646], [271, 229, 320, 32764], [0, 0, -6973, 32016], [0, 0, -3754, 32551], [130, 64, -299, 32765], [0, 0, -7266, 31951], [0, 0, -4087, 32511], [-87, -161, -615, 32761], [0, 0, -6876, 32037], [0, 0, -3800, 32546], [-41, -118, -3104, 32619], [0, 0, -8092, 31752], [0, 0, -4350, 32477]] },
    // 149 pack gummy2 right
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03053819, 0.03642291, -0.00381857], axes: [2, 1, 3], mirror: 1,
        joints: [[6803, -8111, -6185, 30387], [0, 0, -9997, 31205], [0, 0, -2822, 32645], [268, 227, 362, 32763], [0, 0, -6965, 32018], [0, 0, -3754, 32551], [1, 3, -545, 32762], [0, 0, -7029, 32004], [0, 0, -3834, 32542], [-85, -160, -583, 32761], [0, 0, -6888, 32035], [0, 0, -3806, 32545], [-48, -101, -2922, 32636], [0, 0, -8053, 31762], [0, 0, -4331, 32479]] },
    // 149 pack gummy3 left
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03041677, 0.03679468, -0.00382475], axes: [2, 1, 3], mirror: 1,
        joints: [[6930, -7927, -6329, 30377], [0, 0, -9943, 31222], [0, 0, -2791, 32648], [270, 224, 232, 32764], [0, 0, -7001, 32010], [0, 0, -3773, 32549], [-1, -2, -558, 32762], [0, 0, -6996, 32011], [0, 0, -3811, 32545], [-84, -156, -729, 32758], [0, 0, -6902, 32032], [0, 0, -3817, 32544], [-31, -91, -3023, 32627], [0, 0, -8022, 31770], [0, 0, -4324, 32480]] },
    // 149 pack gummy3 right
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03050540, 0.03611341, -0.00339393], axes: [2, 1, 3], mirror: 1,
        joints: [[6784, -8104, -6184, 30393], [0, 0, -10382, 31079], [0, 0, -2870, 32641], [280, 248, 164, 32764], [0, 0, -6920, 32028], [0, 0, -3731, 32554], [-3, -5, -752, 32758], [0, 0, -6982, 32015], [0, 0, -3809, 32545], [-85, -159, -756, 32758], [0, 0, -6882, 32036], [0, 0, -3809, 32545], [-30, -92, -3108, 32619], [0, 0, -8056, 31761], [0, 0, -4338, 32479]] },
    // 149 pack pop left
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03063500, 0.03382506, -0.00171627], axes: [2, 1, 3], mirror: 1,
        joints: [[7204, -7352, -6526, 30416], [0, 0, -9955, 31218], [0, 0, -2817, 32646], [282, 268, 61, 32765], [0, 0, -7164, 31974], [0, 0, -3846, 32540], [25, 56, -1094, 32749], [0, 0, -7288, 31946], [0, 0, -3929, 32531], [-70, -87, -688, 32760], [0, 0, -6848, 32043], [0, 0, -3792, 32547], [8, 24, -1687, 32724], [0, 0, -7354, 31931], [0, 0, -4047, 32516]] },
    // 149 pack pop right
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03067742, 0.03361294, -0.00223674], axes: [2, 1, 3], mirror: 1,
        joints: [[7242, -7440, -6619, 30366], [0, 0, -9929, 31227], [0, 0, -2805, 32647], [267, 217, 196, 32765], [0, 0, -7054, 31999], [0, 0, -3798, 32546], [4, 12, -1074, 32749], [0, 0, -7250, 31955], [0, 0, -3914, 32532], [-78, -140, -556, 32762], [0, 0, -6836, 32046], [0, 0, -3793, 32547], [14, 39, -1540, 32731], [0, 0, -7286, 31947], [0, 0, -4016, 32520]] },
    // 149 pack pop1 left
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03038328, 0.03349023, -0.00250285], axes: [2, 1, 3], mirror: 1,
        joints: [[7243, -7172, -6499, 30456], [0, 0, -9874, 31244], [0, 0, -2802, 32647], [263, 227, -112, 32765], [0, 0, -7183, 31970], [0, 0, -3847, 32540], [11, 26, -1265, 32743], [0, 0, -7332, 31936], [0, 0, -3943, 32529], [-80, -169, -805, 32757], [0, 0, -6945, 32023], [0, 0, -3828, 32543], [21, 51, -1706, 32723], [0, 0, -7352, 31931], [0, 0, -4046, 32516]] },
    // 149 pack pop1 right
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03043797, 0.03342181, -0.00221103], axes: [2, 1, 3], mirror: 1,
        joints: [[7345, -7323, -6734, 30344], [0, 0, -10107, 31169], [0, 0, -2852, 32643], [267, 222, 8, 32765], [0, 0, -7110, 31986], [0, 0, -3814, 32544], [4, 11, -1184, 32746], [0, 0, -7282, 31948], [0, 0, -3928, 32531], [-79, -146, -760, 32758], [0, 0, -6904, 32031], [0, 0, -3810, 32545], [13, 40, -1693, 32723], [0, 0, -7350, 31932], [0, 0, -4047, 32516]] },
    // 149 pack pop2 left
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03015485, 0.03331287, -0.00228784], axes: [2, 1, 3], mirror: 1,
        joints: [[7359, -7060, -6656, 30420], [0, 0, -10036, 31192], [0, 0, -2791, 32648], [258, 222, -314, 32764], [0, 0, -7253, 31954], [0, 0, -3869, 32538], [8, 20, -1363, 32739], [0, 0, -7370, 31927], [0, 0, -3963, 32526], [-75, -143, -972, 32752], [0, 0, -6995, 32012], [0, 0, -3855, 32539], [24, 54, -1885, 32713], [0, 0, -7417, 31916], [0, 0, -4074, 32513]] },
    // 149 pack pop2 right
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03036542, 0.03347490, -0.00234917], axes: [2, 1, 3], mirror: 1,
        joints: [[7416, -7154, -6751, 30363], [0, 0, -10092, 31174], [0, 0, -2839, 32644], [267, 225, -141, 32765], [0, 0, -7177, 31971], [0, 0, -3841, 32541], [11, 28, -1260, 32743], [0, 0, -7366, 31928], [0, 0, -3969, 32526], [-76, -143, -889, 32755], [0, 0, -6971, 32017], [0, 0, -3842, 32541], [7, 18, -1868, 32714], [0, 0, -7446, 31910], [0, 0, -4083, 32512]] },
    // 149 pack pop3 left
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03025529, 0.03334527, -0.00205099], axes: [2, 1, 3], mirror: 1,
        joints: [[7420, -6925, -6688, 30429], [0, 0, -10069, 31181], [0, 0, -2788, 32648], [254, 219, -501, 32761], [0, 0, -7339, 31935], [0, 0, -3901, 32534], [12, 30, -1505, 32732], [0, 0, -7441, 31911], [0, 0, -3989, 32523], [-64, -138, -1166, 32746], [0, 0, -7098, 31989], [0, 0, -3892, 32535], [36, -37, -2012, 32705], [0, 0, -7759, 31835], [0, 0, -4369, 32474]] },
    // 149 pack pop3 right
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.03007380, 0.03268997, -0.00251542], axes: [2, 1, 3], mirror: 1,
        joints: [[7419, -6937, -6789, 30404], [0, 0, -9891, 31239], [0, 0, -2800, 32647], [254, 198, -323, 32764], [0, 0, -7256, 31954], [0, 0, -3870, 32538], [11, 25, -1376, 32738], [0, 0, -7422, 31915], [0, 0, -3990, 32523], [-71, -134, -1074, 32749], [0, 0, -7084, 31992], [0, 0, -3886, 32536], [9, 28, -2040, 32703], [0, 0, -7536, 31889], [0, 0, -4124, 32506]] },
    // 150 bar base left
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04583052, 0.02486764, 0.01309852], axes: [3, 2, 1], mirror: 1,
        joints: [[-6163, -8239, 7386, 30220], [0, 0, -11564, 30658], [0, 0, -12244, 30393], [-141, -318, -10189, 31141], [0, 0, -17168, 27910], [0, 0, -8673, 31598], [-731, -593, -9595, 31316], [0, 0, -18500, 27045], [0, 0, -9944, 31222], [-860, -350, -7734, 31828], [0, 0, -18341, 27153], [0, 0, -9708, 31296], [-888, -190, -11198, 30781], [0, 0, -21621, 24621], [0, 0, -11818, 30561]] },
    // 150 bar base right
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.05540384, 0.03135935, -0.01171863], axes: [3, 2, 1], mirror: 1,
        joints: [[-5269, -8271, 439, 31262], [0, 0, -12646, 30229], [0, 0, -13225, 29979], [431, -52, -9644, 31313], [0, 0, -15708, 28756], [0, 0, -8390, 31675], [-416, -432, -8900, 31530], [0, 0, -17392, 27771], [0, 0, -9254, 31433], [-910, -347, -6973, 32002], [0, 0, -17279, 27841], [0, 0, -9438, 31378], [-181, -70, -12225, 30401], [0, 0, -18450, 27079], [0, 0, -10253, 31122]] },
    // 150 bar sealed left
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04564232, 0.03293800, 0.00401004], axes: [3, 2, 1], mirror: 1,
        joints: [[-4082, -9228, 1156, 31153], [0, 0, -13957, 29646], [0, 0, -11298, 30758], [225, -88, -8802, 31562], [0, 0, -16255, 28451], [0, 0, -8463, 31655], [-544, -500, -8680, 31588], [0, 0, -17341, 27802], [0, 0, -9164, 31459], [-982, -391, -6478, 32103], [0, 0, -17255, 27856], [0, 0, -9396, 31391], [-1028, -215, -10426, 31046], [0, 0, -21617, 24625], [0, 0, -11854, 30548]] },
    // 150 bar sealed right
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.04579484, 0.03299974, 0.00375005], axes: [3, 2, 1], mirror: 1,
        joints: [[-4023, -9408, 1200, 31105], [0, 0, -14116, 29571], [0, 0, -11933, 30517], [227, -85, -8669, 31599], [0, 0, -16329, 28408], [0, 0, -8493, 31647], [-454, -448, -8622, 31606], [0, 0, -17523, 27688], [0, 0, -9268, 31429], [-945, -352, -6314, 32137], [0, 0, -17332, 27808], [0, 0, -9444, 31377], [-1054, -219, -10414, 31049], [0, 0, -21680, 24570], [0, 0, -11927, 30519]] },
    // 151 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1054200], offset: [0.06123708, 0.02859584, 0.00303941], axes: [1, -2, 3], mirror: 1,
        joints: [[-4475, -13321, -4175, 29305], [0, 0, -9351, 31405], [0, 0, -4819, 32411], [41, 89, -9578, 31336], [0, 0, -14444, 29412], [0, 0, -7097, 31989], [223, 161, -9907, 31232], [0, 0, -14559, 29355], [0, 0, -7173, 31972], [-250, -186, -8178, 31728], [0, 0, -13785, 29726], [0, 0, -6913, 32029], [301, 138, -8843, 31549], [0, 0, -13549, 29834], [0, 0, -6778, 32058]] },
    // 151 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1054200], offset: [0.06111180, 0.02885268, 0.00264318], axes: [1, -2, 3], mirror: 1,
        joints: [[-4434, -13224, -4165, 29356], [0, 0, -9544, 31346], [0, 0, -4801, 32413], [39, 88, -9560, 31341], [0, 0, -14383, 29442], [0, 0, -7069, 31995], [285, 204, -9948, 31218], [0, 0, -14428, 29419], [0, 0, -7109, 31986], [-249, -189, -8409, 31668], [0, 0, -13438, 29885], [0, 0, -6707, 32073], [209, 161, -8851, 31548], [0, 0, -13583, 29819], [0, 0, -6796, 32055]] },
    // 152 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1018000], offset: [0.07220428, 0.04910311, 0.00334690], axes: [1, -2, 3], mirror: 1,
        joints: [[-3579, -15339, 359, 28731], [0, 0, -13602, 29811], [0, 0, -7275, 31949], [134, 95, -3079, 32622], [0, 0, -9312, 31416], [0, 0, -4660, 32434], [24, 28, -3965, 32526], [0, 0, -9724, 31291], [0, 0, -4891, 32400], [-231, -254, -2923, 32635], [0, 0, -9188, 31452], [0, 0, -4698, 32428], [-55, -58, -3796, 32546], [0, 0, -9706, 31297], [0, 0, -4964, 32389]] },
    // 152 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1018000], offset: [0.07212502, 0.04900702, 0.00334690], axes: [1, -2, 3], mirror: 1,
        joints: [[-3562, -15338, 334, 28734], [0, 0, -13585, 29818], [0, 0, -7275, 31949], [134, 95, -3071, 32622], [0, 0, -9307, 31417], [0, 0, -4659, 32434], [24, 28, -3960, 32527], [0, 0, -9721, 31292], [0, 0, -4890, 32400], [-232, -255, -2905, 32636], [0, 0, -9171, 31457], [0, 0, -4693, 32429], [-57, -60, -3765, 32550], [0, 0, -9690, 31301], [0, 0, -4961, 32389]] },
    // 153 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1286500], offset: [0.06900524, 0.05276414, -0.00034723], axes: [1, -2, 3], mirror: 1,
        joints: [[-2372, -13144, -1319, 29892], [0, 0, -10774, 30945], [0, 0, -5151, 32360], [141, -110, -5806, 32248], [0, 0, -10525, 31031], [0, 0, -5377, 32323], [75, 155, -6459, 32124], [0, 0, -10864, 30914], [0, 0, -5321, 32332], [-110, -120, -5379, 32322], [0, 0, -10274, 31115], [0, 0, -4978, 32387], [-120, -452, -3551, 32571], [0, 0, -9701, 31298], [0, 0, -4904, 32398]] },
    // 153 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1286500], offset: [0.06907139, 0.05236736, -0.00000010], axes: [1, -2, 3], mirror: 1,
        joints: [[-2535, -13316, -1729, 29781], [0, 0, -11462, 30697], [0, 0, -5658, 32275], [134, -103, -5767, 32255], [0, 0, -10674, 30980], [0, 0, -5550, 32294], [75, 155, -6507, 32114], [0, 0, -10889, 30905], [0, 0, -5329, 32331], [-105, -110, -5478, 32306], [0, 0, -10254, 31121], [0, 0, -4915, 32396], [-281, -320, -3369, 32591], [0, 0, -9718, 31293], [0, 0, -4987, 32385]] },
    // 154 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1138400], offset: [0.06563965, 0.03651308, -0.00455969], axes: [1, -2, 3], mirror: 1,
        joints: [[-3781, -13968, -3890, 29140], [0, 0, -8493, 31647], [0, 0, -5613, 32283], [19, 8, -7454, 31908], [0, 0, -12139, 30435], [0, 0, -5959, 32221], [139, 109, -7907, 31798], [0, 0, -12417, 30323], [0, 0, -6111, 32192], [-27, -22, -6504, 32115], [0, 0, -11558, 30661], [0, 0, -5764, 32256], [-252, -213, -5586, 32286], [0, 0, -10997, 30866], [0, 0, -5531, 32297]] },
    // 154 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1138400], offset: [0.06562303, 0.03650219, -0.00455857], axes: [1, -2, 3], mirror: 1,
        joints: [[-3779, -13966, -3893, 29141], [0, 0, -8495, 31647], [0, 0, -5613, 32283], [19, 8, -7452, 31908], [0, 0, -12138, 30436], [0, 0, -5959, 32221], [138, 109, -7902, 31799], [0, 0, -12414, 30324], [0, 0, -6110, 32192], [-27, -22, -6504, 32115], [0, 0, -11557, 30661], [0, 0, -5764, 32256], [-250, -212, -5600, 32283], [0, 0, -11001, 30865], [0, 0, -5532, 32297]] },
    // 155 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1167700], offset: [0.07988144, 0.04762112, -0.00447015], axes: [1, -2, 3], mirror: 1,
        joints: [[-6531, -14038, -960, 28862], [0, 0, -11801, 30568], [0, 0, -5701, 32267], [1448, 2961, -4609, 32273], [0, 0, -10427, 31064], [0, 0, -3947, 32528], [809, 534, -5489, 32289], [0, 0, -7975, 31782], [0, 0, -3316, 32599], [-716, -783, -5544, 32277], [0, 0, -7145, 31979], [0, 0, -3417, 32588], [-362, -306, -10308, 31100], [0, 0, -11832, 30556], [0, 0, -5523, 32298]] },
    // 155 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1167700], offset: [0.08018199, 0.04686916, -0.00548796], axes: [1, -2, 3], mirror: 1,
        joints: [[-6275, -14163, -755, 28864], [0, 0, -12545, 30271], [0, 0, -4344, 32478], [1579, 4034, -5753, 31966], [0, 0, -8044, 31764], [0, 0, -4044, 32517], [508, 897, -3837, 32525], [0, 0, -10702, 30970], [0, 0, -4119, 32507], [-594, -928, -4562, 32429], [0, 0, -9192, 31451], [0, 0, -4593, 32443], [-587, -420, -10826, 30918], [0, 0, -12546, 30270], [0, 0, -5799, 32250]] },
    // 156 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1138500], offset: [0.06247526, 0.04584732, 0.00007909], axes: [1, -2, 3], mirror: 1,
        joints: [[-1968, -12434, -3289, 30073], [0, 0, -10075, 31179], [0, 0, -6444, 32127], [56, 40, -5925, 32227], [0, 0, -12007, 30488], [0, 0, -6093, 32196], [97, 76, -6972, 32017], [0, 0, -12696, 30207], [0, 0, -6373, 32141], [-184, -180, -4861, 32403], [0, 0, -11408, 30717], [0, 0, -5940, 32224], [-652, -612, -3267, 32591], [0, 0, -10572, 31015], [0, 0, -5581, 32288]] },
    // 156 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1138500], offset: [0.06210156, 0.04579808, 0.00003945], axes: [1, -2, 3], mirror: 1,
        joints: [[-1958, -12353, -3304, 30105], [0, 0, -10015, 31199], [0, 0, -6394, 32137], [56, 40, -5917, 32228], [0, 0, -12028, 30480], [0, 0, -6098, 32195], [98, 76, -6958, 32020], [0, 0, -12733, 30192], [0, 0, -6369, 32142], [-189, -186, -4865, 32403], [0, 0, -11433, 30708], [0, 0, -5940, 32224], [-651, -611, -3267, 32592], [0, 0, -10590, 31008], [0, 0, -5588, 32287]] },
    // 157 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1180000], offset: [0.06689897, 0.05183521, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-2062, -13186, -1949, 29862], [0, 0, -11351, 30738], [0, 0, -6161, 32183], [10, 10, -5589, 32287], [0, 0, -10565, 31017], [0, 0, -5255, 32343], [57, 132, -6211, 32173], [0, 0, -10970, 30876], [0, 0, -5353, 32327], [-122, -145, -5039, 32377], [0, 0, -10408, 31070], [0, 0, -5224, 32348], [-287, -344, -3303, 32597], [0, 0, -9660, 31311], [0, 0, -4934, 32393]] },
    // 157 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1180000], offset: [0.06687552, 0.05180162, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-2063, -13187, -1945, 29862], [0, 0, -11349, 30739], [0, 0, -6161, 32183], [10, 10, -5591, 32286], [0, 0, -10565, 31017], [0, 0, -5256, 32343], [57, 132, -6213, 32172], [0, 0, -10969, 30876], [0, 0, -5353, 32327], [-122, -145, -5043, 32376], [0, 0, -10406, 31071], [0, 0, -5223, 32348], [-288, -345, -3309, 32596], [0, 0, -9656, 31312], [0, 0, -4931, 32394]] },
    // 159 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0963400], offset: [0.06288270, 0.03820320, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3515, -13340, -3363, 29530], [0, 0, -9871, 31245], [0, 0, -5517, 32299], [31, 24, -7165, 31974], [0, 0, -12266, 30385], [0, 0, -6052, 32203], [89, 69, -7899, 31800], [0, 0, -12595, 30250], [0, 0, -6225, 32170], [-70, -57, -6435, 32129], [0, 0, -11744, 30590], [0, 0, -5899, 32232], [-351, -289, -5429, 32311], [0, 0, -11182, 30800], [0, 0, -5673, 32272]] },
    // 160 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0811200], offset: [0.06995814, 0.03826794, 0.00518310], axes: [1, -2, 3], mirror: 1,
        joints: [[-4301, -14296, -3706, 28932], [0, 0, -10137, 31159], [0, 0, -4794, 32414], [84, 73, -6987, 32013], [0, 0, -11938, 30515], [0, 0, -5843, 32242], [97, 83, -7731, 31842], [0, 0, -12218, 30404], [0, 0, -5986, 32216], [-50, -42, -6358, 32144], [0, 0, -11394, 30722], [0, 0, -5673, 32272], [-170, -148, -5699, 32267], [0, 0, -10991, 30869], [0, 0, -5525, 32298]] },
    // 160 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0811200], offset: [0.07004256, 0.03862891, 0.00519966], axes: [1, -2, 3], mirror: 1,
        joints: [[-4636, -14387, -3302, 28884], [0, 0, -9831, 31257], [0, 0, -4513, 32455], [85, 74, -6928, 32026], [0, 0, -11908, 30527], [0, 0, -5833, 32244], [96, 82, -7646, 31862], [0, 0, -12168, 30424], [0, 0, -5972, 32218], [-51, -43, -6329, 32150], [0, 0, -11383, 30726], [0, 0, -5668, 32273], [-170, -147, -5689, 32269], [0, 0, -10986, 30870], [0, 0, -5522, 32298]] },
    // 161 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.06019906, 0.03553399, 0.00000190], axes: [1, -2, 3], mirror: 1,
        joints: [[-3901, -12801, -3573, 29696], [0, 0, -10624, 30997], [0, 0, -3769, 32550], [98, -90, -7870, 31807], [0, 0, -13198, 29991], [0, 0, -6525, 32111], [69, 104, -8482, 31650], [0, 0, -13575, 29823], [0, 0, -6765, 32061], [-95, -71, -7008, 32009], [0, 0, -12692, 30209], [0, 0, -6435, 32129], [-396, -300, -6092, 32192], [0, 0, -12170, 30423], [0, 0, -6227, 32170]] },
    // 161 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.06016466, 0.03549806, 0.00000229], axes: [1, -2, 3], mirror: 1,
        joints: [[-3898, -12797, -3580, 29697], [0, 0, -10621, 30998], [0, 0, -3769, 32550], [98, -90, -7875, 31806], [0, 0, -13202, 29990], [0, 0, -6526, 32111], [69, 104, -8486, 31649], [0, 0, -13578, 29822], [0, 0, -6766, 32061], [-95, -71, -7011, 32008], [0, 0, -12694, 30208], [0, 0, -6435, 32129], [-396, -300, -6092, 32192], [0, 0, -12171, 30423], [0, 0, -6227, 32170]] },
    // 163 pack base left
    HandFit { centre: [-0.0011000, 0.0000000, -0.0800000], offset: [0.02895154, 0.05776528, 0.00352120], axes: [-2, -1, 3], mirror: 1,
        joints: [[2503, -1855, -7422, 31763], [0, 0, -4628, 32438], [0, 0, -3652, 32563], [93, 288, -444, 32763], [0, 0, -5613, 32283], [0, 0, -3193, 32611], [-113, -728, -885, 32747], [0, 0, -7772, 31832], [0, 0, -3962, 32527], [-3084, -2972, -29, 32486], [0, 0, -9085, 31482], [0, 0, -4002, 32522], [3951, 4052, -16184, 27924], [0, 0, -21061, 25102], [0, 0, -7637, 31865]] },
    // 163 pack base right
    HandFit { centre: [-0.0011000, 0.0000000, -0.0800000], offset: [0.03200316, 0.05354349, 0.00665145], axes: [-2, -1, 3], mirror: 1,
        joints: [[2013, -3348, -7937, 31550], [0, 0, -5476, 32306], [0, 0, -3800, 32546], [77, 188, -906, 32754], [0, 0, -6992, 32012], [0, 0, -3793, 32547], [-193, -614, -1148, 32741], [0, 0, -8447, 31659], [0, 0, -4275, 32487], [-2923, -2557, 47, 32536], [0, 0, -10433, 31062], [0, 0, -4605, 32442], [4320, 3193, -15453, 28391], [0, 0, -23510, 22825], [0, 0, -8577, 31624]] },
    // 165 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.06214171, 0.03652846, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-4030, -12945, -3618, 29610], [0, 0, -9932, 31226], [0, 0, -4227, 32493], [23, 1, -7582, 31878], [0, 0, -12742, 30188], [0, 0, -6337, 32148], [73, 98, -8177, 31730], [0, 0, -13235, 29975], [0, 0, -6599, 32096], [-79, -62, -6755, 32063], [0, 0, -12384, 30337], [0, 0, -6265, 32163], [-366, -285, -5869, 32234], [0, 0, -11888, 30534], [0, 0, -6065, 32201]] },
    // 167 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0958700], offset: [0.06206879, 0.03674309, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3969, -12945, -3051, 29682], [0, 0, -11121, 30822], [0, 0, -5383, 32322], [31, 36, -7534, 31889], [0, 0, -12899, 30121], [0, 0, -6391, 32138], [100, 75, -8250, 31711], [0, 0, -13198, 29992], [0, 0, -6542, 32107], [-74, -59, -6801, 32053], [0, 0, -12296, 30372], [0, 0, -6197, 32176], [-331, -263, -6001, 32210], [0, 0, -11821, 30561], [0, 0, -6008, 32212]] },
    // 167 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0958700], offset: [0.06180713, 0.03655114, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3996, -12943, -3046, 29680], [0, 0, -11030, 30855], [0, 0, -5336, 32330], [31, 36, -7553, 31885], [0, 0, -12885, 30127], [0, 0, -6386, 32139], [100, 75, -8273, 31705], [0, 0, -13173, 30002], [0, 0, -6532, 32109], [-74, -59, -6813, 32051], [0, 0, -12300, 30371], [0, 0, -6200, 32175], [-337, -268, -5960, 32217], [0, 0, -11793, 30571], [0, 0, -6006, 32212]] },
    // 172 pack base left
    HandFit { centre: [0.0210000, 0.0000000, -0.0880000], offset: [0.02622068, 0.04822148, 0.02130834], axes: [-2, -1, 3], mirror: 1,
        joints: [[2423, -2234, -7928, 31622], [0, 0, -5445, 32311], [0, 0, -3995, 32522], [27, 65, -1379, 32738], [0, 0, -3726, 32555], [0, 0, -2303, 32686], [2, 3, -2453, 32675], [0, 0, -3452, 32585], [0, 0, -2286, 32687], [-203, -260, -3413, 32587], [0, 0, -1650, 32725], [0, 0, -1721, 32722], [4316, 5008, -7635, 31172], [0, 0, -66, 32767], [0, 0, -1740, 32721]] },
    // 172 pack base right
    HandFit { centre: [0.0210000, 0.0000000, -0.0880000], offset: [0.02600696, 0.05016586, 0.02312421], axes: [-2, -1, 3], mirror: 1,
        joints: [[2571, -2380, -8711, 31393], [0, 0, -6162, 32182], [0, 0, -3928, 32531], [5, 79, -1003, 32752], [0, 0, -4177, 32500], [0, 0, -2605, 32663], [-2, 5, -2246, 32690], [0, 0, -3548, 32574], [0, 0, -2340, 32683], [-183, -317, -3275, 32601], [0, 0, -1748, 32720], [0, 0, -1808, 32717], [4187, 4853, -7973, 31129], [0, 0, -256, 32766], [0, 0, -1799, 32718]] },
    // 173 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.02140056, 0.03898205, -0.01013467], axes: [2, -3, 1], mirror: 0,
        joints: [[2320, -5548, 4425, 31905], [0, 0, -2527, 32669], [0, 0, -1495, 32733], [296, -298, -6001, 32210], [0, 0, -7754, 31836], [0, 0, -3670, 32561], [100, 147, -5558, 32292], [0, 0, -7446, 31910], [0, 0, -3508, 32579], [-307, 327, -3984, 32521], [0, 0, -6241, 32167], [0, 0, -3108, 32619], [-81, 841, -3123, 32607], [0, 0, -6046, 32204], [0, 0, -2941, 32635]] },
    // 173 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.02079385, 0.03924213, -0.01057768], axes: [2, -3, 1], mirror: 0,
        joints: [[2278, -5515, 4685, 31877], [0, 0, -2527, 32669], [0, 0, -1495, 32733], [285, -316, -5933, 32223], [0, 0, -7725, 31843], [0, 0, -3670, 32561], [90, 123, -5347, 32327], [0, 0, -7450, 31909], [0, 0, -3517, 32578], [-707, 425, -3813, 32534], [0, 0, -6329, 32150], [0, 0, -3117, 32618], [-81, 841, -3111, 32608], [0, 0, -6072, 32200], [0, 0, -2951, 32634]] },
    // 174 bar base left
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03619471, 0.04171229, 0.00824914], axes: [3, 2, 1], mirror: 1,
        joints: [[-2271, -7900, 1689, 31674], [0, 0, -11330, 30746], [0, 0, -12697, 30207], [309, -81, -7016, 32005], [0, 0, -15470, 28885], [0, 0, -8453, 31658], [-110, -26, -7472, 31904], [0, 0, -16455, 28336], [0, 0, -8732, 31582], [-1639, -664, -5013, 32333], [0, 0, -15742, 28738], [0, 0, -9163, 31460], [-1857, -394, -9682, 31246], [0, 0, -23774, 22550], [0, 0, -13197, 29992]] },
    // 174 bar base right
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.04848261, 0.03471742, -0.00199550], axes: [3, 2, 1], mirror: 1,
        joints: [[-3464, -7529, 3893, 31462], [0, 0, -11979, 30499], [0, 0, -13616, 29804], [134, -94, -8234, 31715], [0, 0, -15762, 28727], [0, 0, -8561, 31629], [-171, -171, -8617, 31613], [0, 0, -16239, 28460], [0, 0, -9574, 31337], [-1347, -632, -6262, 32129], [0, 0, -16629, 28234], [0, 0, -9057, 31490], [-1013, -146, -10367, 31067], [0, 0, -18478, 27060], [0, 0, -11161, 30808]] },
    // 174 bar sealed left
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03799684, 0.03762932, 0.00100784], axes: [3, 2, 1], mirror: 1,
        joints: [[-1884, -7486, 2325, 31760], [0, 0, -13757, 29739], [0, 0, -14415, 29426], [8, 17, -7594, 31875], [0, 0, -15931, 28633], [0, 0, -8545, 31633], [-130, -74, -7995, 31776], [0, 0, -16794, 28136], [0, 0, -8990, 31510], [-1394, -627, -5572, 32254], [0, 0, -16507, 28306], [0, 0, -9033, 31497], [-1767, -388, -9763, 31226], [0, 0, -23214, 23125], [0, 0, -12920, 30112]] },
    // 174 bar sealed right
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03813371, 0.03806762, 0.00095365], axes: [3, 2, 1], mirror: 1,
        joints: [[-1899, -7522, 2299, 31752], [0, 0, -13827, 29707], [0, 0, -14455, 29406], [-12, 2, -7559, 31883], [0, 0, -15934, 28632], [0, 0, -8540, 31635], [-119, -59, -8003, 31774], [0, 0, -16850, 28103], [0, 0, -9012, 31503], [-1397, -609, -5523, 32262], [0, 0, -16467, 28328], [0, 0, -9021, 31501], [-1765, -386, -9735, 31235], [0, 0, -23186, 23153], [0, 0, -12904, 30119]] },
    // 175 bar base left
    HandFit { centre: [-0.0185700, 0.0001300, 0.0181300], offset: [0.03999864, 0.03591812, 0.00199572], axes: [3, 2, 1], mirror: 1,
        joints: [[-1344, -8161, -2131, 31634], [0, 0, -13588, 29817], [0, 0, -8889, 31538], [57, 37, -9441, 31377], [0, 0, -15922, 28639], [0, 0, -8296, 31700], [41, 22, -10107, 31169], [0, 0, -16297, 28427], [0, 0, -8518, 31640], [-180, -107, -8554, 31630], [0, 0, -15077, 29092], [0, 0, -7981, 31780], [-1029, -724, -6703, 32049], [0, 0, -13766, 29735], [0, 0, -7380, 31925]] },
    // 175 bar base right
    HandFit { centre: [-0.0185700, 0.0001300, 0.0181300], offset: [0.03990170, 0.03599650, 0.00200000], axes: [3, 2, 1], mirror: 1,
        joints: [[-1371, -8237, -2101, 31615], [0, 0, -13565, 29827], [0, 0, -8889, 31538], [57, 37, -9429, 31381], [0, 0, -15912, 28644], [0, 0, -8293, 31700], [40, 22, -10092, 31174], [0, 0, -16283, 28435], [0, 0, -8515, 31641], [-181, -107, -8538, 31634], [0, 0, -15063, 29100], [0, 0, -7978, 31781], [-1029, -724, -6705, 32049], [0, 0, -13768, 29734], [0, 0, -7380, 31925]] },
    // 176 bar base left
    HandFit { centre: [-0.0185800, 0.0001300, 0.0181300], offset: [0.03999861, 0.03591790, 0.00199555], axes: [3, 2, 1], mirror: 1,
        joints: [[-1344, -8161, -2131, 31634], [0, 0, -13588, 29817], [0, 0, -8889, 31538], [57, 37, -9441, 31377], [0, 0, -15922, 28638], [0, 0, -8296, 31700], [41, 22, -10107, 31169], [0, 0, -16297, 28427], [0, 0, -8518, 31640], [-180, -107, -8554, 31630], [0, 0, -15077, 29092], [0, 0, -7981, 31780], [-1029, -724, -6703, 32049], [0, 0, -13766, 29735], [0, 0, -7380, 31925]] },
    // 176 bar base right
    HandFit { centre: [-0.0185800, 0.0001300, 0.0181300], offset: [0.03990160, 0.03599650, 0.00200000], axes: [3, 2, 1], mirror: 1,
        joints: [[-1371, -8237, -2101, 31615], [0, 0, -13565, 29827], [0, 0, -8889, 31538], [57, 37, -9429, 31381], [0, 0, -15912, 28644], [0, 0, -8293, 31700], [40, 22, -10092, 31174], [0, 0, -16283, 28435], [0, 0, -8515, 31641], [-181, -107, -8538, 31634], [0, 0, -15063, 29100], [0, 0, -7978, 31781], [-1029, -724, -6705, 32049], [0, 0, -13768, 29734], [0, 0, -7380, 31925]] },
    // 177 bar base left
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03973124, 0.03727299, 0.00817089], axes: [3, 2, 1], mirror: 1,
        joints: [[-1547, -9894, 1596, 31158], [0, 0, -13302, 29946], [0, 0, -13512, 29851], [181, 54, -7632, 31865], [0, 0, -15803, 28705], [0, 0, -9328, 31411], [-197, -46, -8161, 31734], [0, 0, -16744, 28166], [0, 0, -8853, 31548], [-1464, -685, -5491, 32263], [0, 0, -16701, 28191], [0, 0, -9039, 31496], [-1712, -350, -9492, 31313], [0, 0, -22407, 23908], [0, 0, -12597, 30249]] },
    // 177 bar base right
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.04297569, 0.03967076, -0.00046615], axes: [3, 2, 1], mirror: 1,
        joints: [[-2663, -6055, 4869, 31721], [0, 0, -13678, 29776], [0, 0, -13568, 29826], [-130, 41, -7652, 31861], [0, 0, -14842, 29213], [0, 0, -8611, 31615], [-311, -57, -8082, 31753], [0, 0, -15863, 28671], [0, 0, -9299, 31420], [-1579, -815, -5809, 32199], [0, 0, -15607, 28811], [0, 0, -9241, 31437], [-1475, -155, -9493, 31327], [0, 0, -21545, 24687], [0, 0, -11952, 30509]] },
    // 177 bar sealed left
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03794241, 0.03766575, 0.00109514], axes: [3, 2, 1], mirror: 1,
        joints: [[-1897, -7466, 2351, 31762], [0, 0, -13806, 29717], [0, 0, -14444, 29412], [11, 18, -7579, 31879], [0, 0, -15939, 28629], [0, 0, -8548, 31632], [-147, -82, -7986, 31778], [0, 0, -16799, 28133], [0, 0, -8990, 31510], [-1396, -628, -5562, 32255], [0, 0, -16507, 28305], [0, 0, -9033, 31497], [-1772, -388, -9764, 31226], [0, 0, -23231, 23109], [0, 0, -12930, 30108]] },
    // 177 bar sealed right
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03813331, 0.03806757, 0.00095364], axes: [3, 2, 1], mirror: 1,
        joints: [[-1899, -7522, 2299, 31752], [0, 0, -13827, 29707], [0, 0, -14455, 29406], [-12, 2, -7559, 31883], [0, 0, -15934, 28632], [0, 0, -8540, 31635], [-119, -59, -8003, 31774], [0, 0, -16850, 28103], [0, 0, -9012, 31503], [-1397, -609, -5523, 32262], [0, 0, -16467, 28328], [0, 0, -9021, 31501], [-1765, -386, -9735, 31235], [0, 0, -23186, 23153], [0, 0, -12904, 30119]] },
    // 178 bar base left
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.04015424, 0.04437364, 0.01066401], axes: [3, 2, 1], mirror: 1,
        joints: [[1202, -8712, -6575, 30872], [0, 0, -5972, 32218], [0, 0, -10143, 31158], [150, -316, -6946, 32020], [0, 0, -14312, 29476], [0, 0, -8141, 31740], [-130, -63, -6850, 32043], [0, 0, -15903, 28649], [0, 0, -8741, 31580], [-1408, -592, -4064, 32478], [0, 0, -15773, 28721], [0, 0, -9213, 31445], [-1766, -310, -8983, 31461], [0, 0, -22487, 23833], [0, 0, -12832, 30150]] },
    // 178 bar base right
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03895522, 0.03957952, 0.01065459], axes: [3, 2, 1], mirror: 1,
        joints: [[-1926, -6070, 1506, 32107], [0, 0, -11016, 30860], [0, 0, -11745, 30590], [57, -10, -7383, 31924], [0, 0, -15654, 28786], [0, 0, -8371, 31680], [-287, -178, -7715, 31844], [0, 0, -16542, 28285], [0, 0, -8838, 31553], [-1463, -725, -5233, 32305], [0, 0, -16288, 28432], [0, 0, -8914, 31531], [-1722, -372, -9538, 31298], [0, 0, -22874, 23462], [0, 0, -12728, 30194]] },
    // 178 bar sealed left
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03799686, 0.03762944, 0.00100789], axes: [3, 2, 1], mirror: 1,
        joints: [[-1884, -7486, 2325, 31760], [0, 0, -13757, 29739], [0, 0, -14415, 29426], [8, 17, -7594, 31875], [0, 0, -15931, 28633], [0, 0, -8545, 31633], [-130, -74, -7995, 31776], [0, 0, -16794, 28136], [0, 0, -8990, 31510], [-1394, -627, -5572, 32254], [0, 0, -16507, 28306], [0, 0, -9033, 31497], [-1767, -388, -9763, 31226], [0, 0, -23214, 23125], [0, 0, -12920, 30112]] },
    // 178 bar sealed right
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03813368, 0.03806762, 0.00095360], axes: [3, 2, 1], mirror: 1,
        joints: [[-1899, -7522, 2299, 31752], [0, 0, -13827, 29707], [0, 0, -14455, 29406], [-12, 2, -7559, 31883], [0, 0, -15934, 28632], [0, 0, -8540, 31635], [-119, -59, -8003, 31774], [0, 0, -16850, 28103], [0, 0, -9012, 31503], [-1397, -609, -5523, 32262], [0, 0, -16467, 28328], [0, 0, -9021, 31501], [-1765, -386, -9735, 31235], [0, 0, -23186, 23153], [0, 0, -12904, 30119]] },
    // 179 bar base left
    HandFit { centre: [0.0003300, 0.0000600, 0.0180100], offset: [0.05274339, 0.03344696, -0.00741974], axes: [3, 1, -2], mirror: 2,
        joints: [[-2011, -11310, -3716, 30461], [0, 0, -9653, 31313], [0, 0, -8849, 31550], [99, 39, -9586, 31333], [0, 0, -15533, 28851], [0, 0, -7952, 31787], [66, 41, -9768, 31277], [0, 0, -15618, 28806], [0, 0, -7991, 31778], [-374, -333, -8043, 31761], [0, 0, -14333, 29466], [0, 0, -7554, 31884], [-616, -419, -7108, 31978], [0, 0, -14323, 29471], [0, 0, -7416, 31917]] },
    // 179 bar base right
    HandFit { centre: [0.0003300, 0.0000600, 0.0180100], offset: [0.05266011, 0.03260057, -0.00715702], axes: [3, 1, -2], mirror: 2,
        joints: [[-2198, -11509, -3788, 30365], [0, 0, -9586, 31333], [0, 0, -8413, 31668], [32, 20, -8758, 31575], [0, 0, -14953, 29156], [0, 0, -7690, 31852], [60, 35, -9299, 31420], [0, 0, -15334, 28958], [0, 0, -7870, 31808], [-218, -133, -7766, 31832], [0, 0, -14495, 29387], [0, 0, -7559, 31883], [-602, -410, -7423, 31907], [0, 0, -14493, 29388], [0, 0, -7606, 31872]] },
    // 183 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0069500], offset: [0.03131319, 0.03123402, -0.00073968], axes: [2, -3, 1], mirror: 0,
        joints: [[843, 1753, 6148, 32126], [0, 0, -3524, 32577], [0, 0, -1595, 32728], [73, -575, -3421, 32583], [0, 0, -5769, 32255], [0, 0, -2693, 32656], [48, 198, -4685, 32430], [0, 0, -6346, 32147], [0, 0, -2851, 32643], [23, 357, -2964, 32631], [0, 0, -5753, 32258], [0, 0, -2779, 32649], [-84, 786, -2690, 32647], [0, 0, -5685, 32270], [0, 0, -2805, 32647]] },
    // 183 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0069500], offset: [0.03137088, 0.03142710, -0.00116311], axes: [2, -3, 1], mirror: 0,
        joints: [[855, 1681, 6162, 32127], [0, 0, -3519, 32577], [0, 0, -1595, 32728], [74, -584, -3380, 32587], [0, 0, -5774, 32254], [0, 0, -2700, 32656], [-97, 307, -4674, 32430], [0, 0, -6316, 32153], [0, 0, -2832, 32644], [14, 334, -2963, 32631], [0, 0, -5718, 32264], [0, 0, -2761, 32650], [-84, 786, -2698, 32646], [0, 0, -5675, 32272], [0, 0, -2800, 32647]] },
    // 184 pack base left
    HandFit { centre: [0.0486503, 0.0000000, -0.0914700], offset: [0.02641333, 0.04087388, 0.00730969], axes: [-2, -1, 3], mirror: 1,
        joints: [[6060, -5444, -5649, 31231], [0, 0, -12221, 30403], [0, 0, -3662, 32562], [197, 202, 55, 32766], [0, 0, -6505, 32115], [0, 0, -3536, 32576], [46, 46, -699, 32759], [0, 0, -6640, 32087], [0, 0, -3597, 32569], [74, 391, -1352, 32737], [0, 0, -7041, 32002], [0, 0, -3882, 32536], [-270, -482, -5167, 32352], [0, 0, -9173, 31457], [0, 0, -4777, 32417]] },
    // 184 pack base right
    HandFit { centre: [0.0486503, 0.0000000, -0.0914700], offset: [0.02491923, 0.03843567, 0.00754868], axes: [-2, -1, 3], mirror: 1,
        joints: [[5949, -5452, -5248, 31321], [0, 0, -11922, 30521], [0, 0, -3610, 32568], [189, 211, 485, 32762], [0, 0, -6378, 32140], [0, 0, -3480, 32582], [58, 147, -536, 32762], [0, 0, -6682, 32078], [0, 0, -3686, 32559], [94, 443, -739, 32756], [0, 0, -6739, 32066], [0, 0, -3759, 32551], [-139, -329, -4568, 32445], [0, 0, -8883, 31540], [0, 0, -4718, 32426]] },
    // 184 pack level1 left
    HandFit { centre: [0.0486503, 0.0000000, -0.0914700], offset: [0.02700874, 0.03839691, 0.00667009], axes: [-2, -1, 3], mirror: 1,
        joints: [[5988, -5098, -5255, 31372], [0, 0, -11965, 30504], [0, 0, -3614, 32567], [184, 206, -448, 32763], [0, 0, -6845, 32044], [0, 0, -3653, 32563], [74, 223, -1091, 32748], [0, 0, -6980, 32015], [0, 0, -3803, 32546], [61, 359, -1640, 32724], [0, 0, -7243, 31957], [0, 0, -3954, 32528], [-297, -588, -5020, 32374], [0, 0, -9265, 31430], [0, 0, -4894, 32400]] },
    // 184 pack level1 right
    HandFit { centre: [0.0486503, 0.0000000, -0.0914700], offset: [0.02499961, 0.03874600, 0.00750709], axes: [-2, -1, 3], mirror: 1,
        joints: [[6183, -5007, -5429, 31319], [0, 0, -12194, 30413], [0, 0, -3609, 32568], [185, 199, 5, 32766], [0, 0, -6614, 32093], [0, 0, -3577, 32571], [48, 140, -835, 32756], [0, 0, -6877, 32037], [0, 0, -3775, 32549], [79, 402, -1011, 32749], [0, 0, -6881, 32036], [0, 0, -3817, 32544], [-133, -315, -4545, 32448], [0, 0, -8858, 31547], [0, 0, -4707, 32427]] },
    // 184 pack level2 left
    HandFit { centre: [0.0486503, 0.0000000, -0.0914700], offset: [0.02567885, 0.03975011, 0.01183444], axes: [-2, -1, 3], mirror: 1,
        joints: [[6478, -4374, -5625, 31320], [0, 0, -12278, 30380], [0, 0, -3607, 32568], [174, 178, -321, 32764], [0, 0, -7297, 31944], [0, 0, -3914, 32532], [128, 252, -745, 32757], [0, 0, -7687, 31852], [0, 0, -4228, 32493], [1528, 2045, -3454, 32484], [0, 0, -8263, 31708], [0, 0, -4465, 32461], [-495, -889, -6023, 32193], [0, 0, -9758, 31280], [0, 0, -5173, 32356]] },
    // 184 pack level2 right
    HandFit { centre: [0.0486503, 0.0000000, -0.0914700], offset: [0.02493838, 0.03810875, 0.00753246], axes: [-2, -1, 3], mirror: 1,
        joints: [[6365, -4606, -5566, 31320], [0, 0, -12312, 30366], [0, 0, -3607, 32568], [179, 195, -372, 32764], [0, 0, -6736, 32067], [0, 0, -3625, 32566], [46, 142, -1151, 32746], [0, 0, -6967, 32018], [0, 0, -3806, 32545], [76, 397, -1247, 32741], [0, 0, -6967, 32018], [0, 0, -3851, 32540], [-132, -316, -4628, 32437], [0, 0, -8883, 31540], [0, 0, -4718, 32426]] },
    // 184 pack level3 left
    HandFit { centre: [0.0486503, 0.0000000, -0.0914700], offset: [0.02566553, 0.03888710, 0.00600944], axes: [-2, -1, 3], mirror: 1,
        joints: [[6690, -4149, -5759, 31282], [0, 0, -12795, 30166], [0, 0, -3663, 32562], [186, 178, -1106, 32747], [0, 0, -7179, 31971], [0, 0, -3798, 32546], [49, 155, -1687, 32723], [0, 0, -7291, 31946], [0, 0, -3938, 32530], [74, 408, -1647, 32723], [0, 0, -7294, 31945], [0, 0, -3990, 32523], [-319, -601, -4674, 32425], [0, 0, -9140, 31466], [0, 0, -4861, 32404]] },
    // 184 pack level3 right
    HandFit { centre: [0.0486503, 0.0000000, -0.0914700], offset: [0.02467726, 0.03936701, 0.00699606], axes: [-2, -1, 3], mirror: 1,
        joints: [[6866, -4178, -5286, 31323], [0, 0, -12935, 30106], [0, 0, -3595, 32569], [164, 190, -861, 32755], [0, 0, -6943, 32023], [0, 0, -3711, 32556], [49, 155, -1586, 32728], [0, 0, -7136, 31981], [0, 0, -3874, 32537], [77, 407, -1587, 32726], [0, 0, -7090, 31991], [0, 0, -3900, 32534], [-126, -291, -4370, 32473], [0, 0, -8621, 31613], [0, 0, -4622, 32439]] },
    // 184 pack sealed left
    HandFit { centre: [0.0486503, 0.0000000, -0.0914700], offset: [0.02593909, 0.04265897, 0.01419351], axes: [-2, -1, 3], mirror: 1,
        joints: [[7338, -6285, -8851, 30033], [0, 0, -13958, 29645], [0, 0, -3694, 32558], [185, 194, 172, 32765], [0, 0, -6547, 32106], [0, 0, -3546, 32575], [53, 143, -493, 32763], [0, 0, -6694, 32076], [0, 0, -3695, 32558], [68, 408, -1625, 32724], [0, 0, -7248, 31955], [0, 0, -4011, 32521], [-464, -967, -6625, 32072], [0, 0, -10209, 31136], [0, 0, -5252, 32343]] },
    // 184 pack sealed right
    HandFit { centre: [0.0486503, 0.0000000, -0.0914700], offset: [0.02487283, 0.03858344, 0.00764526], axes: [-2, -1, 3], mirror: 1,
        joints: [[5962, -5442, -5299, 31312], [0, 0, -11984, 30497], [0, 0, -3599, 32569], [193, 210, 497, 32762], [0, 0, -6378, 32140], [0, 0, -3480, 32582], [47, 130, -501, 32763], [0, 0, -6685, 32078], [0, 0, -3689, 32559], [83, 415, -730, 32756], [0, 0, -6732, 32068], [0, 0, -3756, 32551], [-113, -292, -4592, 32442], [0, 0, -8859, 31547], [0, 0, -4704, 32428]] },
    // 186 bar base left
    HandFit { centre: [-0.0185600, 0.0001300, 0.0181300], offset: [0.03999865, 0.03591814, 0.00199569], axes: [3, 2, 1], mirror: 1,
        joints: [[-1344, -8161, -2131, 31634], [0, 0, -13588, 29817], [0, 0, -8889, 31538], [57, 37, -9441, 31377], [0, 0, -15922, 28639], [0, 0, -8296, 31700], [41, 22, -10107, 31169], [0, 0, -16297, 28427], [0, 0, -8518, 31640], [-180, -107, -8554, 31630], [0, 0, -15077, 29092], [0, 0, -7981, 31780], [-1029, -724, -6703, 32049], [0, 0, -13766, 29735], [0, 0, -7380, 31925]] },
    // 186 bar base right
    HandFit { centre: [-0.0185600, 0.0001300, 0.0181300], offset: [0.03990170, 0.03599640, 0.00200000], axes: [3, 2, 1], mirror: 1,
        joints: [[-1371, -8237, -2101, 31615], [0, 0, -13565, 29827], [0, 0, -8889, 31538], [57, 37, -9429, 31381], [0, 0, -15912, 28644], [0, 0, -8293, 31700], [40, 22, -10092, 31174], [0, 0, -16283, 28435], [0, 0, -8515, 31641], [-181, -107, -8538, 31634], [0, 0, -15063, 29100], [0, 0, -7978, 31781], [-1029, -724, -6705, 32049], [0, 0, -13768, 29734], [0, 0, -7380, 31925]] },
    // 187 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0700000], offset: [0.04384332, 0.02877235, -0.00653670], axes: [1, -2, 3], mirror: 1,
        joints: [[-2954, -8651, -2611, 31357], [0, 0, -13098, 30035], [0, 0, -7031, 32004], [-41, 97, -10795, 30937], [0, 0, -17154, 27918], [0, 0, -8936, 31525], [92, 126, -11324, 30748], [0, 0, -17368, 27785], [0, 0, -8960, 31518], [-121, -59, -9863, 31247], [0, 0, -16413, 28360], [0, 0, -8566, 31628], [-645, -372, -8922, 31520], [0, 0, -15808, 28702], [0, 0, -8288, 31701]] },
    // 187 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0700000], offset: [0.04384176, 0.02876901, -0.00653670], axes: [1, -2, 3], mirror: 1,
        joints: [[-2954, -8652, -2611, 31357], [0, 0, -13098, 30035], [0, 0, -7031, 32004], [-41, 97, -10795, 30938], [0, 0, -17153, 27918], [0, 0, -8936, 31525], [92, 126, -11323, 30748], [0, 0, -17368, 27786], [0, 0, -8959, 31518], [-121, -59, -9862, 31247], [0, 0, -16413, 28360], [0, 0, -8566, 31628], [-645, -372, -8922, 31520], [0, 0, -15808, 28702], [0, 0, -8289, 31701]] },
    // 188 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0700000], offset: [0.04048307, 0.03189312, 0.00010707], axes: [1, -2, 3], mirror: 1,
        joints: [[-2179, -7747, -2367, 31675], [0, 0, -13638, 29794], [0, 0, -7048, 32000], [4, 123, -10273, 31115], [0, 0, -17071, 27969], [0, 0, -8931, 31526], [150, 189, -10877, 30908], [0, 0, -17379, 27779], [0, 0, -9111, 31475], [-131, -68, -9535, 31349], [0, 0, -16178, 28495], [0, 0, -8547, 31633], [-866, -490, -8155, 31720], [0, 0, -15103, 29079], [0, 0, -8014, 31772]] },
    // 188 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0700000], offset: [0.04045902, 0.03189504, 0.00016140], axes: [1, -2, 3], mirror: 1,
        joints: [[-2176, -7743, -2372, 31676], [0, 0, -13627, 29799], [0, 0, -7046, 32000], [2, 122, -10303, 31105], [0, 0, -17076, 27966], [0, 0, -8933, 31526], [149, 189, -10862, 30913], [0, 0, -17367, 27786], [0, 0, -9106, 31476], [-131, -68, -9523, 31352], [0, 0, -16173, 28497], [0, 0, -8545, 31633], [-861, -486, -8139, 31725], [0, 0, -15107, 29077], [0, 0, -8017, 31771]] },
    // 190 bar base left
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03634645, 0.03031166, 0.01374980], axes: [3, 2, 1], mirror: 1,
        joints: [[-7162, -6183, 7724, 30405], [0, 0, -14338, 29464], [0, 0, -14534, 29367], [71, -130, -9310, 31416], [0, 0, -16986, 28021], [0, 0, -8215, 31721], [-213, -192, -8702, 31589], [0, 0, -18249, 27215], [0, 0, -9562, 31341], [-1296, -1105, -7548, 31840], [0, 0, -16992, 28017], [0, 0, -9108, 31476], [-1644, -348, -10534, 30982], [0, 0, -23689, 22639], [0, 0, -12639, 30231]] },
    // 190 bar base right
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03717838, 0.04250078, 0.00723841], axes: [3, 2, 1], mirror: 1,
        joints: [[-3521, -5136, 1647, 32128], [0, 0, -12375, 30340], [0, 0, -11108, 30827], [-138, 10, -7849, 31813], [0, 0, -14221, 29520], [0, 0, -7741, 31840], [-145, -84, -8063, 31759], [0, 0, -15587, 28822], [0, 0, -8416, 31668], [664, -1415, -4629, 32401], [0, 0, -16753, 28160], [0, 0, -4882, 32401], [-1790, -376, -10011, 31147], [0, 0, -23715, 22611], [0, 0, -12787, 30169]] },
    // 190 bar sealed left
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03769549, 0.03708932, 0.00218708], axes: [3, 2, 1], mirror: 1,
        joints: [[-2200, -7404, 2938, 31708], [0, 0, -13755, 29740], [0, 0, -14961, 29152], [-74, -24, -8697, 31592], [0, 0, -15042, 29110], [0, 0, -7977, 31781], [-149, -74, -8872, 31543], [0, 0, -16181, 28493], [0, 0, -8571, 31626], [-1106, -828, -6477, 32091], [0, 0, -15864, 28671], [0, 0, -8450, 31659], [-1742, -339, -10234, 31077], [0, 0, -23399, 22938], [0, 0, -12646, 30228]] },
    // 190 bar sealed right
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.03748094, 0.03759060, 0.00109509], axes: [3, 2, 1], mirror: 1,
        joints: [[-2131, -7282, 2885, 31746], [0, 0, -13854, 29694], [0, 0, -15007, 29128], [-123, -59, -8707, 31589], [0, 0, -15044, 29110], [0, 0, -7990, 31778], [-129, -61, -8840, 31552], [0, 0, -16279, 28437], [0, 0, -8665, 31601], [-1182, -891, -6397, 32102], [0, 0, -15847, 28680], [0, 0, -8489, 31648], [-1710, -339, -10462, 31003], [0, 0, -23345, 22993], [0, 0, -12639, 30231]] },
    // 191 palm base left
    HandFit { centre: [0.0002000, 0.0000700, 0.0118500], offset: [0.03478430, 0.02646470, -0.00263720], axes: [2, -3, 1], mirror: 1,
        joints: [[6084, -3559, -4179, 31726], [0, 0, -6750, 32064], [0, 0, -1566, 32730], [123, -363, -2025, 32702], [0, 0, -4889, 32400], [0, 0, -2322, 32685], [13, 80, -2075, 32701], [0, 0, -4961, 32389], [0, 0, -2361, 32682], [-24, 238, -1749, 32719], [0, 0, -4830, 32409], [0, 0, -2358, 32682], [-96, 622, -1707, 32716], [0, 0, -4792, 32415], [0, 0, -2347, 32683]] },
    // 192 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0957600], offset: [0.06262832, 0.03706909, 0.00000023], axes: [1, -2, 3], mirror: 1,
        joints: [[-3401, -13275, -3539, 29553], [0, 0, -9466, 31370], [0, 0, -5610, 32283], [8, 2, -7459, 31907], [0, 0, -12652, 30226], [0, 0, -6267, 32162], [100, 74, -8107, 31748], [0, 0, -12978, 30087], [0, 0, -6439, 32128], [-63, -50, -6671, 32081], [0, 0, -12136, 30437], [0, 0, -6117, 32191], [-345, -275, -5785, 32249], [0, 0, -11654, 30625], [0, 0, -5911, 32230]] },
    // 192 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0957600], offset: [0.06255521, 0.03706882, -0.00000067], axes: [1, -2, 3], mirror: 1,
        joints: [[-3400, -13291, -3535, 29546], [0, 0, -9471, 31368], [0, 0, -5610, 32283], [8, 3, -7428, 31914], [0, 0, -12633, 30234], [0, 0, -6261, 32163], [100, 74, -8114, 31746], [0, 0, -12984, 30085], [0, 0, -6439, 32128], [-61, -48, -6707, 32073], [0, 0, -12164, 30426], [0, 0, -6123, 32190], [-345, -275, -5787, 32249], [0, 0, -11655, 30624], [0, 0, -5911, 32229]] },
    // 193 pack base left
    HandFit { centre: [-0.0414995, -0.0006100, -0.0834800], offset: [0.02758738, 0.03930872, 0.00202834], axes: [2, 1, 3], mirror: 1,
        joints: [[2874, -3582, -7443, 31578], [0, 0, -7451, 31909], [0, 0, -5157, 32359], [280, 211, 168, 32765], [0, 0, -6283, 32159], [0, 0, -3488, 32581], [-13, 5, -362, 32765], [0, 0, -6520, 32112], [0, 0, -3656, 32562], [-58, -108, -417, 32764], [0, 0, -6514, 32113], [0, 0, -3664, 32562], [5, 30, -1626, 32727], [0, 0, -7128, 31982], [0, 0, -3941, 32529]] },
    // 193 pack base right
    HandFit { centre: [-0.0414995, -0.0006100, -0.0834800], offset: [0.02707714, 0.03867335, 0.00165482], axes: [2, 1, 3], mirror: 1,
        joints: [[2790, -3802, -7319, 31589], [0, 0, -7297, 31944], [0, 0, -5158, 32359], [274, 200, -83, 32765], [0, 0, -6400, 32136], [0, 0, -3524, 32577], [-9, 11, -522, 32763], [0, 0, -6606, 32094], [0, 0, -3691, 32558], [-54, -117, -624, 32761], [0, 0, -6602, 32095], [0, 0, -3691, 32558], [-10, -3, -1762, 32720], [0, 0, -7205, 31965], [0, 0, -3973, 32525]] },
    // 194 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0496200], offset: [0.07129601, 0.04075542, 0.00082049], axes: [1, -2, 3], mirror: 1,
        joints: [[-3761, -14612, -3428, 28884], [0, 0, -9146, 31465], [0, 0, -5416, 32316], [10, 4, -6301, 32155], [0, 0, -11222, 30786], [0, 0, -5517, 32299], [85, 75, -7063, 31996], [0, 0, -11654, 30625], [0, 0, -5735, 32261], [-78, -66, -5693, 32269], [0, 0, -10891, 30904], [0, 0, -5447, 32311], [-195, -179, -4877, 32401], [0, 0, -10443, 31058], [0, 0, -5280, 32339]] },
    // 194 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0496200], offset: [0.07173029, 0.04158304, 0.00117200], axes: [1, -2, 3], mirror: 1,
        joints: [[-3656, -14593, -3580, 28888], [0, 0, -9202, 31449], [0, 0, -5393, 32320], [6, -1, -6333, 32149], [0, 0, -11112, 30825], [0, 0, -5452, 32310], [81, 70, -7109, 31986], [0, 0, -11440, 30705], [0, 0, -5599, 32285], [-75, -61, -5485, 32305], [0, 0, -11076, 30838], [0, 0, -5560, 32292], [-184, -169, -4852, 32405], [0, 0, -10547, 31023], [0, 0, -5327, 32331]] },
    // 195 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0931900], offset: [0.06817705, 0.03288044, -0.01831332], axes: [1, -2, 3], mirror: 1,
        joints: [[-4798, -15501, -2736, 28335], [0, 0, -9364, 31401], [0, 0, -6285, 32159], [13, -2, -7191, 31968], [0, 0, -11942, 30513], [0, 0, -5853, 32240], [96, 78, -7633, 31865], [0, 0, -12174, 30422], [0, 0, -5982, 32216], [-34, -30, -6212, 32173], [0, 0, -11331, 30745], [0, 0, -5651, 32276], [-296, -264, -5158, 32356], [0, 0, -10712, 30967], [0, 0, -5399, 32319]] },
    // 195 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0931900], offset: [0.06831977, 0.03300966, -0.01843944], axes: [1, -2, 3], mirror: 1,
        joints: [[-4818, -15504, -2696, 28334], [0, 0, -9411, 31387], [0, 0, -6296, 32156], [13, -2, -7181, 31970], [0, 0, -11935, 30516], [0, 0, -5851, 32240], [96, 78, -7621, 31868], [0, 0, -12165, 30425], [0, 0, -5980, 32217], [-34, -30, -6204, 32174], [0, 0, -11326, 30747], [0, 0, -5650, 32276], [-296, -264, -5161, 32356], [0, 0, -10714, 30966], [0, 0, -5400, 32319]] },
    // 196 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1002100], offset: [0.06018930, 0.03730979, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3414, -12731, -3302, 29817], [0, 0, -10399, 31073], [0, 0, -5660, 32274], [42, 25, -7314, 31940], [0, 0, -13035, 30063], [0, 0, -6527, 32110], [92, 66, -7975, 31782], [0, 0, -13439, 29884], [0, 0, -6738, 32067], [-99, -85, -6463, 32123], [0, 0, -12615, 30241], [0, 0, -6461, 32124], [-430, -333, -5487, 32300], [0, 0, -12003, 30489], [0, 0, -6174, 32180]] },
    // 196 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1002100], offset: [0.06035553, 0.03667989, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3661, -12751, -3083, 29802], [0, 0, -10422, 31065], [0, 0, -5563, 32291], [39, 31, -7398, 31921], [0, 0, -13141, 30017], [0, 0, -6554, 32105], [93, 67, -8069, 31758], [0, 0, -13509, 29853], [0, 0, -6754, 32063], [-94, -82, -6564, 32103], [0, 0, -12689, 30210], [0, 0, -6478, 32120], [-417, -323, -5618, 32277], [0, 0, -12092, 30454], [0, 0, -6196, 32176]] },
    // 197 pack base left
    HandFit { centre: [-0.0558453, -0.0000000, -0.0760500], offset: [0.02988393, 0.03722881, 0.00613051], axes: [2, 1, 3], mirror: 1,
        joints: [[990, -4458, -7251, 31627], [0, 0, -6920, 32028], [0, 0, -6689, 32077], [199, 143, 148, 32766], [0, 0, -6174, 32180], [0, 0, -3394, 32591], [7, -13, -752, 32758], [0, 0, -6232, 32169], [0, 0, -3385, 32592], [-69, -124, -412, 32764], [0, 0, -6305, 32155], [0, 0, -3544, 32575], [-62, -142, -1458, 32734], [0, 0, -7030, 32004], [0, 0, -3908, 32533]] },
    // 197 pack base right
    HandFit { centre: [-0.0558453, -0.0000000, -0.0760500], offset: [0.02953778, 0.03483011, 0.00739644], axes: [2, 1, 3], mirror: 1,
        joints: [[853, -4705, -7183, 31610], [0, 0, -6912, 32030], [0, 0, -6645, 32086], [201, 136, 268, 32765], [0, 0, -6260, 32163], [0, 0, -3435, 32586], [-78, -216, -552, 32762], [0, 0, -6571, 32101], [0, 0, -3634, 32565], [-73, 47, -586, 32762], [0, 0, -6135, 32188], [0, 0, -3415, 32589], [-6, -59, -1704, 32723], [0, 0, -6999, 32011], [0, 0, -3889, 32535]] },
    // 198 pack base left
    HandFit { centre: [0.0613994, 0.0000000, -0.0619400], offset: [0.02455402, 0.03203701, -0.01225330], axes: [-2, 1, -3], mirror: 1,
        joints: [[-4261, 3528, -7072, 31513], [0, 0, 922, 32754], [0, 0, -14560, 29354], [180, 425, 921, 32751], [0, 0, -7504, 31896], [0, 0, -3991, 32523], [-5, -19, -69, 32767], [0, 0, -7201, 31966], [0, 0, -3908, 32533], [-193, -274, -1086, 32747], [0, 0, -7351, 31932], [0, 0, -4031, 32518], [48, 91, -2682, 32657], [0, 0, -8012, 31772], [0, 0, -4328, 32480]] },
    // 198 pack base right
    HandFit { centre: [0.0613994, 0.0000000, -0.0619400], offset: [0.02423015, 0.03174022, -0.01290904], axes: [-2, 1, -3], mirror: 1,
        joints: [[-4399, 3243, -6952, 31551], [0, 0, 1040, 32750], [0, 0, -14613, 29328], [181, 422, 985, 32749], [0, 0, -7503, 31896], [0, 0, -3990, 32523], [-4, -18, -19, 32767], [0, 0, -7190, 31969], [0, 0, -3901, 32534], [-206, -349, -969, 32750], [0, 0, -7328, 31937], [0, 0, -4027, 32519], [46, 89, -2600, 32664], [0, 0, -7989, 31778], [0, 0, -4320, 32481]] },
    // 199 bar base left
    HandFit { centre: [-0.0130100, 0.0000000, 0.0056000], offset: [0.01817939, 0.04088192, 0.02669973], axes: [3, 2, 1], mirror: 1,
        joints: [[11632, -6404, -4878, 29556], [0, 0, -13491, 29861], [0, 0, -14736, 29266], [-879, -518, -10049, 31171], [0, 0, -23328, 23010], [0, 0, -13893, 29676], [-271, -202, -13060, 30050], [0, 0, -23543, 22790], [0, 0, -14143, 29558], [-967, -563, -7889, 31783], [0, 0, -22000, 24283], [0, 0, -12400, 30330], [531, 456, -5432, 32306], [0, 0, -17722, 27561], [0, 0, -10343, 31092]] },
    // 199 bar base right
    HandFit { centre: [-0.0130100, 0.0000000, 0.0056000], offset: [0.01950790, 0.03975004, 0.02161635], axes: [3, 2, 1], mirror: 1,
        joints: [[11630, -6035, -3689, 29806], [0, 0, -13396, 29904], [0, 0, -14959, 29153], [-740, -410, -11428, 30698], [0, 0, -22749, 23583], [0, 0, -13550, 29834], [-372, -160, -11065, 30840], [0, 0, -23851, 22468], [0, 0, -14084, 29586], [-1123, -547, -7123, 31959], [0, 0, -21792, 24470], [0, 0, -12364, 30345], [-265, 75, -4686, 32429], [0, 0, -17791, 27516], [0, 0, -10108, 31169]] },
    // 200 palm base left
    HandFit { centre: [0.0000000, -0.0019400, 0.0150000], offset: [0.03484547, 0.03704865, 0.00561601], axes: [2, -3, 1], mirror: 1,
        joints: [[2625, -582, 226, 32656], [0, 0, -5942, 32224], [0, 0, -1937, 32710], [183, -315, -3211, 32607], [0, 0, -5899, 32232], [0, 0, -2726, 32653], [79, 216, -3346, 32595], [0, 0, -5927, 32227], [0, 0, -2737, 32652], [-49, 194, -2850, 32642], [0, 0, -5644, 32277], [0, 0, -2676, 32658], [-127, 682, -2617, 32655], [0, 0, -5556, 32293], [0, 0, -2688, 32657]] },
    // 200 palm base right
    HandFit { centre: [0.0000000, -0.0019400, 0.0150000], offset: [0.03142192, 0.03423467, 0.00764995], axes: [2, -3, 1], mirror: 1,
        joints: [[2527, -1245, -294, 32644], [0, 0, -5906, 32230], [0, 0, -1937, 32710], [183, -315, -3211, 32607], [0, 0, -5899, 32232], [0, 0, -2726, 32653], [79, 216, -3346, 32595], [0, 0, -5927, 32227], [0, 0, -2737, 32652], [-49, 194, -2850, 32642], [0, 0, -5644, 32277], [0, 0, -2676, 32658], [-127, 682, -2617, 32655], [0, 0, -5556, 32293], [0, 0, -2688, 32657]] },
    // 201 palm base left
    HandFit { centre: [-0.0004400, -0.0002200, 0.0036100], offset: [0.01350228, 0.02881705, 0.01556209], axes: [2, -3, 1], mirror: 1,
        joints: [[1762, -1820, -7507, 31795], [0, 0, -9107, 31476], [0, 0, -2358, 32682], [353, -151, -4387, 32470], [0, 0, -8970, 31515], [0, 0, -4125, 32506], [26, 114, -4330, 32479], [0, 0, -8883, 31540], [0, 0, -4056, 32515], [-185, -41, -3558, 32573], [0, 0, -8103, 31749], [0, 0, -3778, 32548], [-241, 489, -3237, 32602], [0, 0, -7620, 31869], [0, 0, -3602, 32568]] },
    // 201 palm base right
    HandFit { centre: [-0.0004400, -0.0002200, 0.0036100], offset: [0.01470490, 0.02957690, 0.01211460], axes: [2, -3, 1], mirror: 1,
        joints: [[2103, -1646, -6853, 31931], [0, 0, -9158, 31461], [0, 0, -2358, 32682], [352, -150, -4389, 32469], [0, 0, -8970, 31515], [0, 0, -4125, 32506], [26, 114, -4331, 32479], [0, 0, -8883, 31540], [0, 0, -4056, 32515], [-185, -41, -3558, 32573], [0, 0, -8103, 31749], [0, 0, -3778, 32548], [-241, 489, -3237, 32602], [0, 0, -7620, 31869], [0, 0, -3602, 32568]] },
    // 202 palm base left
    HandFit { centre: [-0.0008000, -0.0021000, 0.0036100], offset: [0.02168213, 0.02191153, 0.01247782], axes: [2, -3, 1], mirror: 1,
        joints: [[3747, -2058, -4956, 32107], [0, 0, -7304, 31943], [0, 0, -2220, 32692], [197, -332, -5700, 32265], [0, 0, -9503, 31359], [0, 0, -4373, 32474], [22, -33, -5768, 32255], [0, 0, -9430, 31381], [0, 0, -4335, 32479], [-181, -124, -5022, 32379], [0, 0, -8536, 31636], [0, 0, -3896, 32535], [-234, 571, -4586, 32439], [0, 0, -7971, 31783], [0, 0, -3676, 32560]] },
    // 202 palm base right
    HandFit { centre: [-0.0008000, -0.0021000, 0.0036100], offset: [0.02374941, 0.02292328, 0.01277158], axes: [2, -3, 1], mirror: 1,
        joints: [[3994, -1519, -5104, 32084], [0, 0, -7449, 31909], [0, 0, -2220, 32692], [197, -332, -5700, 32265], [0, 0, -9503, 31359], [0, 0, -4373, 32474], [22, -33, -5768, 32255], [0, 0, -9430, 31381], [0, 0, -4335, 32479], [-181, -124, -5022, 32379], [0, 0, -8536, 31636], [0, 0, -3896, 32535], [-234, 571, -4586, 32439], [0, 0, -7971, 31783], [0, 0, -3676, 32560]] },
    // 204 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0355200], offset: [0.06415618, 0.04087737, -0.00500684], axes: [1, -2, 3], mirror: 1,
        joints: [[-2978, -12537, -5171, 29680], [0, 0, -7285, 31947], [0, 0, -5296, 32336], [105, 85, -7326, 31937], [0, 0, -12026, 30480], [0, 0, -5890, 32233], [-28, -18, -8423, 31666], [0, 0, -12677, 30215], [0, 0, -6214, 32172], [-137, -35, -7488, 31900], [0, 0, -12211, 30407], [0, 0, -6087, 32197], [100, 64, -7784, 31829], [0, 0, -12331, 30358], [0, 0, -6157, 32183]] },
    // 204 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0355200], offset: [0.06414920, 0.04088454, -0.00497513], axes: [1, -2, 3], mirror: 1,
        joints: [[-2963, -12551, -5185, 29673], [0, 0, -7301, 31943], [0, 0, -5295, 32336], [104, 85, -7322, 31938], [0, 0, -12029, 30479], [0, 0, -5892, 32233], [-27, -16, -8417, 31668], [0, 0, -12671, 30218], [0, 0, -6211, 32173], [-137, -36, -7490, 31899], [0, 0, -12212, 30406], [0, 0, -6087, 32197], [99, 64, -7780, 31830], [0, 0, -12330, 30359], [0, 0, -6156, 32183]] },
    // 205 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0145600], offset: [0.06734157, 0.04100066, -0.01259746], axes: [1, -2, 3], mirror: 1,
        joints: [[-3167, -13394, -4421, 29406], [0, 0, -8309, 31696], [0, 0, -5069, 32373], [114, 124, -7025, 32005], [0, 0, -11656, 30624], [0, 0, -5692, 32269], [-180, -277, -8249, 31710], [0, 0, -12340, 30354], [0, 0, -6095, 32195], [-168, 77, -8738, 31580], [0, 0, -12536, 30274], [0, 0, -6475, 32121], [42, -22, -10998, 30866], [0, 0, -13097, 30036], [0, 0, -6416, 32133]] },
    // 205 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0145600], offset: [0.06736918, 0.04123739, -0.01270188], axes: [1, -2, 3], mirror: 1,
        joints: [[-3129, -13393, -4460, 29404], [0, 0, -8166, 31733], [0, 0, -4999, 32383], [111, 126, -6995, 32011], [0, 0, -11626, 30635], [0, 0, -5681, 32271], [-231, -188, -8231, 31715], [0, 0, -12331, 30358], [0, 0, -6051, 32203], [-56, -175, -8861, 31546], [0, 0, -12344, 30353], [0, 0, -6142, 32186], [57, 2, -10964, 30878], [0, 0, -13093, 30037], [0, 0, -6413, 32133]] },
    // 207 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1306300], offset: [0.06985008, 0.03907672, 0.00000672], axes: [1, -2, 3], mirror: 1,
        joints: [[-3851, -14372, -3994, 28919], [0, 0, -8860, 31546], [0, 0, -4827, 32410], [-111, 104, -6928, 32026], [0, 0, -11504, 30681], [0, 0, -5594, 32286], [57, 128, -7793, 31827], [0, 0, -12063, 30466], [0, 0, -5902, 32231], [-51, -42, -6451, 32126], [0, 0, -11330, 30746], [0, 0, -5644, 32277], [-186, -166, -5920, 32227], [0, 0, -11008, 30863], [0, 0, -5531, 32297]] },
    // 207 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1306300], offset: [0.06998500, 0.03934816, -0.00009965], axes: [1, -2, 3], mirror: 1,
        joints: [[-3963, -14340, -3906, 28932], [0, 0, -8817, 31558], [0, 0, -4829, 32409], [-112, 103, -6935, 32024], [0, 0, -11509, 30679], [0, 0, -5596, 32286], [57, 127, -7770, 31832], [0, 0, -12051, 30470], [0, 0, -5896, 32232], [-49, -41, -6416, 32133], [0, 0, -11336, 30744], [0, 0, -5647, 32277], [-198, -176, -5774, 32253], [0, 0, -11013, 30861], [0, 0, -5540, 32295]] },
    // 208 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0314800], offset: [0.06558068, 0.04270103, -0.00021420], axes: [1, -2, 3], mirror: 1,
        joints: [[-2704, -12792, -4321, 29733], [0, 0, -8381, 31677], [0, 0, -5553, 32293], [-50, -72, -7478, 31902], [0, 0, -12270, 30383], [0, 0, -6082, 32198], [-21, -21, -8192, 31726], [0, 0, -12744, 30187], [0, 0, -6299, 32156], [-42, -39, -7211, 31964], [0, 0, -12029, 30479], [0, 0, -6048, 32204], [14, 13, -6967, 32018], [0, 0, -11990, 30494], [0, 0, -6076, 32199]] },
    // 208 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0314800], offset: [0.06580522, 0.04285321, -0.00009833], axes: [1, -2, 3], mirror: 1,
        joints: [[-2606, -12818, -4382, 29722], [0, 0, -8422, 31666], [0, 0, -5553, 32293], [-67, -86, -7482, 31901], [0, 0, -12271, 30382], [0, 0, -6079, 32198], [-34, -32, -8199, 31725], [0, 0, -12741, 30188], [0, 0, -6299, 32156], [-20, -20, -7198, 31967], [0, 0, -12020, 30483], [0, 0, -6047, 32204], [18, 16, -6997, 32011], [0, 0, -12004, 30489], [0, 0, -6081, 32198]] },
    // 209 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0883600], offset: [0.05285096, 0.02276925, -0.01784997], axes: [1, -2, 3], mirror: 1,
        joints: [[-2872, -14443, 2024, 29202], [0, 0, -15567, 28833], [0, 0, -14802, 29233], [34, 26, -8279, 31704], [0, 0, -15492, 28874], [0, 0, -8140, 31740], [-361, -94, -5733, 32259], [0, 0, -14669, 29300], [0, 0, -7991, 31778], [-2480, -1742, -3103, 32479], [0, 0, -14204, 29528], [0, 0, -7887, 31804], [-1443, -791, -3412, 32547], [0, 0, -14877, 29195], [0, 0, -8211, 31722]] },
    // 209 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0883600], offset: [0.05255545, 0.02262707, -0.01747281], axes: [1, -2, 3], mirror: 1,
        joints: [[-2586, -14335, 1722, 29301], [0, 0, -15347, 28950], [0, 0, -14607, 29331], [40, 31, -8299, 31698], [0, 0, -15428, 28907], [0, 0, -8110, 31748], [-395, -131, -5864, 32235], [0, 0, -14531, 29369], [0, 0, -7978, 31781], [-2597, -1854, -2927, 32480], [0, 0, -14583, 29343], [0, 0, -8055, 31761], [-1415, -759, -3341, 32557], [0, 0, -15134, 29063], [0, 0, -8303, 31698]] },
    // 210 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1138400], offset: [0.06555023, 0.03489120, -0.00450667], axes: [1, -2, 3], mirror: 1,
        joints: [[-3735, -14083, -3808, 29102], [0, 0, -8561, 31629], [0, 0, -5744, 32260], [20, 9, -7902, 31800], [0, 0, -12483, 30296], [0, 0, -6096, 32195], [109, 83, -8295, 31699], [0, 0, -12661, 30222], [0, 0, -6203, 32174], [-18, -15, -6888, 32035], [0, 0, -11850, 30549], [0, 0, -5893, 32233], [-216, -178, -6016, 32209], [0, 0, -11363, 30734], [0, 0, -5700, 32267]] },
    // 210 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1138400], offset: [0.06555046, 0.03489129, -0.00450697], axes: [1, -2, 3], mirror: 1,
        joints: [[-3736, -14083, -3807, 29101], [0, 0, -8561, 31629], [0, 0, -5744, 32260], [20, 9, -7902, 31800], [0, 0, -12482, 30296], [0, 0, -6096, 32195], [109, 83, -8295, 31699], [0, 0, -12661, 30222], [0, 0, -6203, 32174], [-18, -15, -6888, 32035], [0, 0, -11850, 30549], [0, 0, -5893, 32233], [-217, -178, -6015, 32209], [0, 0, -11362, 30734], [0, 0, -5700, 32267]] },
    // 211 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0927800], offset: [0.06803323, 0.04031276, 0.00455160], axes: [1, -2, 3], mirror: 1,
        joints: [[-3785, -14356, -3291, 29024], [0, 0, -9475, 31367], [0, 0, -5726, 32263], [52, 8, -6375, 32141], [0, 0, -11480, 30690], [0, 0, -5634, 32279], [95, 82, -7112, 31986], [0, 0, -11873, 30540], [0, 0, -5843, 32242], [-59, -52, -5719, 32264], [0, 0, -11042, 30851], [0, 0, -5514, 32300], [-299, -275, -4791, 32412], [0, 0, -10512, 31035], [0, 0, -5299, 32336]] },
    // 211 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0927800], offset: [0.06804104, 0.04031997, 0.00455160], axes: [1, -2, 3], mirror: 1,
        joints: [[-3792, -14352, -3289, 29026], [0, 0, -9476, 31367], [0, 0, -5729, 32262], [52, 8, -6374, 32141], [0, 0, -11480, 30690], [0, 0, -5634, 32279], [95, 82, -7110, 31986], [0, 0, -11872, 30541], [0, 0, -5842, 32242], [-59, -52, -5718, 32264], [0, 0, -11042, 30851], [0, 0, -5514, 32300], [-299, -275, -4791, 32412], [0, 0, -10512, 31035], [0, 0, -5298, 32336]] },
    // 212 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1139700], offset: [0.06558289, 0.04843665, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-2857, -12894, -2243, 29904], [0, 0, -11564, 30659], [0, 0, -6952, 32021], [51, 15, -4882, 32401], [0, 0, -10017, 31198], [0, 0, -5030, 32379], [88, 81, -5881, 32235], [0, 0, -10841, 30922], [0, 0, -5391, 32320], [-194, -209, -3872, 32536], [0, 0, -9911, 31232], [0, 0, -5075, 32372], [-372, -394, -3075, 32618], [0, 0, -9689, 31302], [0, 0, -5027, 32379]] },
    // 212 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1139700], offset: [0.06545775, 0.04833451, 0.00000021], axes: [1, -2, 3], mirror: 1,
        joints: [[-2858, -12909, -2245, 29897], [0, 0, -11541, 30667], [0, 0, -6950, 32022], [51, 15, -4888, 32400], [0, 0, -10022, 31197], [0, 0, -5031, 32379], [88, 81, -5894, 32232], [0, 0, -10850, 30919], [0, 0, -5393, 32320], [-194, -208, -3876, 32536], [0, 0, -9914, 31231], [0, 0, -5075, 32372], [-374, -395, -3050, 32620], [0, 0, -9674, 31306], [0, 0, -5023, 32380]] },
    // 213 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1027500], offset: [0.06225235, 0.03709399, -0.00472991], axes: [1, -2, 3], mirror: 1,
        joints: [[-3276, -14141, -3170, 29205], [0, 0, -10355, 31088], [0, 0, -7396, 31921], [265, 260, -8117, 31744], [0, 0, -12430, 30318], [0, 0, -6067, 32200], [102, 80, -7196, 31967], [0, 0, -11983, 30497], [0, 0, -5908, 32230], [-71, -68, -5419, 32316], [0, 0, -10893, 30903], [0, 0, -5480, 32306], [-477, -482, -3885, 32529], [0, 0, -9968, 31214], [0, 0, -5081, 32371]] },
    // 213 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1027500], offset: [0.06169528, 0.03701271, -0.00475288], axes: [1, -2, 3], mirror: 1,
        joints: [[-3307, -13985, -3173, 29276], [0, 0, -10356, 31087], [0, 0, -7423, 31915], [253, 249, -8094, 31750], [0, 0, -12449, 30310], [0, 0, -6084, 32197], [103, 81, -7256, 31953], [0, 0, -11911, 30526], [0, 0, -5862, 32238], [-74, -77, -5471, 32307], [0, 0, -10773, 30945], [0, 0, -5432, 32314], [-505, -440, -3901, 32527], [0, 0, -9799, 31268], [0, 0, -4965, 32389]] },
    // 214 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0327400], offset: [0.07222258, 0.04970445, -0.00114527], axes: [1, -2, 3], mirror: 1,
        joints: [[-2645, -13813, -3908, 29336], [0, 0, -8546, 31633], [0, 0, -5783, 32253], [63, -1, -6400, 32136], [0, 0, -10755, 30952], [0, 0, -5276, 32339], [44, 40, -7389, 31923], [0, 0, -11397, 30721], [0, 0, -5591, 32287], [-95, -78, -6211, 32173], [0, 0, -10761, 30950], [0, 0, -5379, 32322], [-15, -16, -5903, 32231], [0, 0, -10636, 30993], [0, 0, -5361, 32325]] },
    // 214 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0327400], offset: [0.07242699, 0.04972224, -0.00181123], axes: [1, -2, 3], mirror: 1,
        joints: [[-2656, -13811, -3910, 29336], [0, 0, -8596, 31619], [0, 0, -5777, 32254], [-22, -109, -6404, 32135], [0, 0, -10743, 30956], [0, 0, -5263, 32341], [18, 20, -7423, 31915], [0, 0, -11403, 30719], [0, 0, -5582, 32288], [-94, -70, -6303, 32155], [0, 0, -10807, 30933], [0, 0, -5386, 32321], [40, 47, -5775, 32254], [0, 0, -10593, 31007], [0, 0, -5344, 32328]] },
    // 215 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0348400], offset: [0.06541427, 0.03815525, -0.01420722], axes: [1, -2, 3], mirror: 1,
        joints: [[-3728, -13782, -3788, 29249], [0, 0, -9098, 31479], [0, 0, -5398, 32319], [5, 3, -7150, 31977], [0, 0, -11928, 30519], [0, 0, -5844, 32242], [-68, -83, -7739, 31840], [0, 0, -12275, 30381], [0, 0, -6032, 32207], [-1, 15, -6799, 32054], [0, 0, -11734, 30594], [0, 0, -5859, 32239], [6, -23, -7805, 31824], [0, 0, -12256, 30389], [0, 0, -6114, 32192]] },
    // 215 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0348400], offset: [0.06520412, 0.03791394, -0.01418043], axes: [1, -2, 3], mirror: 1,
        joints: [[-3737, -13797, -3767, 29243], [0, 0, -9039, 31496], [0, 0, -5397, 32320], [3, 1, -7181, 31970], [0, 0, -11928, 30519], [0, 0, -5843, 32242], [-67, -82, -7753, 31836], [0, 0, -12275, 30381], [0, 0, -6035, 32206], [-1, 14, -6807, 32052], [0, 0, -11737, 30593], [0, 0, -5861, 32239], [6, -23, -7764, 31834], [0, 0, -12234, 30397], [0, 0, -6107, 32193]] },
    // 216 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1306400], offset: [0.06629886, 0.03829189, -0.00612332], axes: [1, -2, 3], mirror: 1,
        joints: [[-4033, -13925, -3429, 29185], [0, 0, -8989, 31510], [0, 0, -6093, 32196], [-28, -21, -7028, 32005], [0, 0, -11698, 30608], [0, 0, -5725, 32263], [106, 84, -7699, 31849], [0, 0, -12098, 30452], [0, 0, -5912, 32229], [-40, -34, -6251, 32165], [0, 0, -11301, 30757], [0, 0, -5626, 32280], [-278, -246, -5283, 32336], [0, 0, -10775, 30945], [0, 0, -5422, 32315]] },
    // 216 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1306400], offset: [0.06626495, 0.03825407, -0.00611144], axes: [1, -2, 3], mirror: 1,
        joints: [[-4028, -13921, -3440, 29186], [0, 0, -8986, 31511], [0, 0, -6093, 32196], [-28, -21, -7031, 32004], [0, 0, -11700, 30607], [0, 0, -5726, 32263], [106, 84, -7701, 31849], [0, 0, -12100, 30451], [0, 0, -5912, 32229], [-40, -34, -6253, 32165], [0, 0, -11302, 30756], [0, 0, -5626, 32280], [-278, -246, -5284, 32336], [0, 0, -10775, 30945], [0, 0, -5422, 32315]] },
    // 217 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0780000], offset: [0.04423673, 0.02593691, -0.00277748], axes: [2, 1, 3], mirror: 1,
        joints: [[4989, -5118, 3908, 31738], [0, 0, -13610, 29807], [0, 0, -4429, 32466], [-178, -113, -10315, 31100], [0, 0, -16339, 28403], [0, 0, -8444, 31660], [60, 82, -10377, 31080], [0, 0, -16418, 28357], [0, 0, -8527, 31638], [-136, -74, -8824, 31556], [0, 0, -15308, 28971], [0, 0, -8027, 31769], [-776, -498, -7657, 31846], [0, 0, -14241, 29510], [0, 0, -7514, 31894]] },
    // 217 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0780000], offset: [0.04467953, 0.02671182, -0.00264014], axes: [2, 1, 3], mirror: 1,
        joints: [[4985, -5109, 3923, 31738], [0, 0, -13600, 29811], [0, 0, -4429, 32466], [-3, -9, -10740, 30957], [0, 0, -16612, 28244], [0, 0, -8567, 31627], [-28, 32, -11139, 30816], [0, 0, -16905, 28070], [0, 0, -8744, 31579], [-36, -26, -10291, 31109], [0, 0, -16234, 28463], [0, 0, -8440, 31661], [-824, -525, -7464, 31891], [0, 0, -14084, 29586], [0, 0, -7449, 31909]] },
    // 218 pack base left
    HandFit { centre: [-0.0262229, 0.0000000, 0.0505300], offset: [0.02689025, 0.04044976, -0.00005285], axes: [2, 1, 3], mirror: 1,
        joints: [[4439, -5014, -6085, 31493], [0, 0, -9743, 31285], [0, 0, -5265, 32341], [97, 187, -593, 32761], [0, 0, -8591, 31621], [0, 0, -4613, 32441], [44, 314, -2082, 32699], [0, 0, -9606, 31327], [0, 0, -4984, 32386], [-237, -388, -546, 32759], [0, 0, -7925, 31794], [0, 0, -4367, 32475], [-7, -25, -2139, 32697], [0, 0, -8471, 31653], [0, 0, -4582, 32445]] },
    // 218 pack base right
    HandFit { centre: [-0.0262229, 0.0000000, 0.0505300], offset: [0.02676340, 0.04012790, 0.00010356], axes: [2, 1, 3], mirror: 1,
        joints: [[4514, -4979, -6284, 31449], [0, 0, -9891, 31239], [0, 0, -5244, 32345], [92, 175, -701, 32759], [0, 0, -8620, 31613], [0, 0, -4622, 32439], [40, 305, -2091, 32699], [0, 0, -9580, 31335], [0, 0, -4971, 32388], [-241, -399, -561, 32759], [0, 0, -7915, 31797], [0, 0, -4362, 32475], [-5, -23, -2152, 32696], [0, 0, -8468, 31654], [0, 0, -4581, 32445]] },
    // 219 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0540000], offset: [0.03950562, 0.02445442, -0.01748193], axes: [1, -2, 3], mirror: 0,
        joints: [[-3248, -8263, -1671, 31497], [0, 0, -13590, 29816], [0, 0, -9627, 31321], [-162, -78, -11643, 30628], [0, 0, -18186, 27257], [0, 0, -9463, 31371], [245, 109, -11938, 30514], [0, 0, -18200, 27248], [0, 0, -9503, 31359], [-99, -42, -10599, 31005], [0, 0, -17138, 27928], [0, 0, -9024, 31500], [-716, -332, -9379, 31386], [0, 0, -16401, 28367], [0, 0, -8702, 31590]] },
    // 219 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0540000], offset: [0.03942322, 0.02432183, -0.01760723], axes: [1, -2, 3], mirror: 0,
        joints: [[-3225, -8244, -1730, 31501], [0, 0, -13569, 29825], [0, 0, -9627, 31321], [-189, -89, -11627, 30634], [0, 0, -18194, 27252], [0, 0, -9470, 31369], [245, 109, -11959, 30506], [0, 0, -18220, 27234], [0, 0, -9508, 31357], [-98, -42, -10622, 30997], [0, 0, -17160, 27915], [0, 0, -9030, 31498], [-713, -331, -9404, 31379], [0, 0, -16419, 28356], [0, 0, -8706, 31589]] },
    // 220 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0540000], offset: [0.03975713, 0.03426392, -0.00073495], axes: [1, -2, 3], mirror: 0,
        joints: [[-73, -7286, -3040, 31802], [0, 0, -12770, 30176], [0, 0, -6937, 32024], [-7, 0, -10599, 31006], [0, 0, -17094, 27955], [0, 0, -8946, 31522], [102, 68, -11180, 30801], [0, 0, -17397, 27768], [0, 0, -9119, 31473], [-130, -56, -9726, 31290], [0, 0, -16222, 28469], [0, 0, -8564, 31628], [-859, -449, -8163, 31719], [0, 0, -15147, 29056], [0, 0, -8078, 31756]] },
    // 220 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0540000], offset: [0.03961460, 0.03430595, -0.00070055], axes: [1, -2, 3], mirror: 0,
        joints: [[-52, -7271, -3073, 31802], [0, 0, -12791, 30167], [0, 0, -6934, 32025], [-7, 0, -10629, 30995], [0, 0, -17085, 27960], [0, 0, -8942, 31523], [105, 69, -11266, 30769], [0, 0, -17368, 27785], [0, 0, -9097, 31479], [-131, -57, -9740, 31286], [0, 0, -16201, 28482], [0, 0, -8553, 31631], [-862, -451, -8140, 31725], [0, 0, -15119, 29070], [0, 0, -8065, 31759]] },
    // 221 pack base left
    HandFit { centre: [-0.0382228, 0.0000000, 0.0462400], offset: [0.03421981, 0.03915436, -0.00546354], axes: [2, 1, 3], mirror: 1,
        joints: [[2162, -6469, -8700, 30846], [0, 0, -3892, 32535], [0, 0, -4110, 32508], [136, 164, 438, 32763], [0, 0, -6224, 32170], [0, 0, -3409, 32589], [-58, -43, -642, 32761], [0, 0, -6881, 32036], [0, 0, -3814, 32544], [-106, -199, -151, 32766], [0, 0, -6506, 32115], [0, 0, -3662, 32562], [-48, -213, -2451, 32674], [0, 0, -7742, 31839], [0, 0, -4228, 32493]] },
    // 221 pack base right
    HandFit { centre: [-0.0382228, 0.0000000, 0.0462400], offset: [0.03409611, 0.03904511, -0.00525554], axes: [2, 1, 3], mirror: 1,
        joints: [[2090, -6545, -8559, 30874], [0, 0, -3719, 32555], [0, 0, -4056, 32515], [157, 239, 310, 32764], [0, 0, -6249, 32166], [0, 0, -3409, 32589], [-2, 20, -738, 32759], [0, 0, -6824, 32049], [0, 0, -3757, 32551], [-100, -176, -89, 32766], [0, 0, -6508, 32114], [0, 0, -3672, 32561], [-70, -252, -2414, 32677], [0, 0, -7753, 31836], [0, 0, -4231, 32493]] },
    // 222 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0930000], offset: [0.03921760, 0.02708056, 0.00145295], axes: [1, 2, -3], mirror: 0,
        joints: [[-3014, -6743, -3186, 31764], [0, 0, -12868, 30135], [0, 0, -7578, 31879], [-229, -64, -11974, 30500], [0, 0, -18394, 27117], [0, 0, -9602, 31329], [248, 136, -12492, 30291], [0, 0, -18589, 26984], [0, 0, -9683, 31303], [41, -32, -11682, 30614], [0, 0, -17689, 27582], [0, 0, -9313, 31416], [-84, -32, -11918, 30523], [0, 0, -17843, 27483], [0, 0, -9383, 31395]] },
    // 222 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0930000], offset: [0.03921519, 0.02702556, 0.00130743], axes: [1, 2, -3], mirror: 0,
        joints: [[-3030, -6796, -3164, 31754], [0, 0, -12859, 30138], [0, 0, -7581, 31878], [-228, -63, -11939, 30514], [0, 0, -18382, 27125], [0, 0, -9597, 31330], [244, 135, -12519, 30280], [0, 0, -18603, 26974], [0, 0, -9689, 31302], [40, -34, -11682, 30614], [0, 0, -17699, 27576], [0, 0, -9319, 31414], [-95, -35, -11925, 30520], [0, 0, -17844, 27482], [0, 0, -9384, 31395]] },
    // 222 wrap level1 left
    HandFit { centre: [0.0000000, 0.0000000, 0.0930000], offset: [0.03973837, 0.02890264, 0.00133890], axes: [1, 2, -3], mirror: 0,
        joints: [[-2759, -5880, -3311, 31946], [0, 0, -12835, 30149], [0, 0, -7587, 31876], [-237, -70, -12243, 30393], [0, 0, -18544, 27015], [0, 0, -9672, 31307], [247, 138, -12695, 30206], [0, 0, -18676, 26924], [0, 0, -9722, 31292], [46, -31, -12021, 30482], [0, 0, -17854, 27476], [0, 0, -9388, 31393], [1, -15, -12667, 30220], [0, 0, -18191, 27254], [0, 0, -9539, 31348]] },
    // 222 wrap level1 right
    HandFit { centre: [0.0000000, 0.0000000, 0.0930000], offset: [0.03955254, 0.02882943, 0.00120088], axes: [1, 2, -3], mirror: 0,
        joints: [[-2765, -5883, -3259, 31950], [0, 0, -12780, 30172], [0, 0, -7590, 31876], [-235, -71, -12324, 30360], [0, 0, -18535, 27021], [0, 0, -9663, 31310], [245, 137, -12732, 30191], [0, 0, -18688, 26916], [0, 0, -9729, 31289], [43, -32, -12022, 30482], [0, 0, -17847, 27480], [0, 0, -9385, 31394], [3, -14, -12681, 30214], [0, 0, -18194, 27251], [0, 0, -9540, 31347]] },
    // 222 wrap level2 left
    HandFit { centre: [0.0000000, 0.0000000, 0.0930000], offset: [0.04001231, 0.02936431, 0.00108467], axes: [1, 2, -3], mirror: 0,
        joints: [[-2411, -5258, -3406, 32072], [0, 0, -12822, 30154], [0, 0, -7633, 31865], [-259, -87, -12944, 30101], [0, 0, -18781, 26850], [0, 0, -9769, 31277], [232, 145, -13064, 30049], [0, 0, -18803, 26835], [0, 0, -9775, 31275], [56, -28, -12258, 30388], [0, 0, -17945, 27416], [0, 0, -9427, 31382], [-16, -19, -12644, 30229], [0, 0, -18172, 27266], [0, 0, -9531, 31350]] },
    // 222 wrap level2 right
    HandFit { centre: [0.0000000, 0.0000000, 0.0930000], offset: [0.03985412, 0.02936278, 0.00120937], axes: [1, 2, -3], mirror: 0,
        joints: [[-2357, -5251, -3547, 32062], [0, 0, -12810, 30159], [0, 0, -7584, 31877], [-281, -86, -13049, 30055], [0, 0, -18799, 26838], [0, 0, -9775, 31275], [248, 142, -13091, 30037], [0, 0, -18837, 26811], [0, 0, -9798, 31268], [51, -29, -12260, 30387], [0, 0, -17931, 27425], [0, 0, -9422, 31383], [-17, -19, -12644, 30229], [0, 0, -18163, 27272], [0, 0, -9527, 31352]] },
    // 222 wrap level3 left
    HandFit { centre: [0.0000000, 0.0000000, 0.0930000], offset: [0.03934850, 0.02924061, 0.00144170], axes: [1, 2, -3], mirror: 0,
        joints: [[-2299, -5125, -3590, 32082], [0, 0, -12633, 30234], [0, 0, -7457, 31907], [-257, -82, -13312, 29940], [0, 0, -18846, 26805], [0, 0, -9790, 31270], [243, 141, -13166, 30004], [0, 0, -18833, 26814], [0, 0, -9792, 31270], [61, -26, -12268, 30384], [0, 0, -17937, 27422], [0, 0, -9423, 31383], [-16, -19, -12651, 30226], [0, 0, -18169, 27268], [0, 0, -9530, 31351]] },
    // 222 wrap level3 right
    HandFit { centre: [0.0000000, 0.0000000, 0.0930000], offset: [0.03932480, 0.02925106, 0.00145024], axes: [1, 2, -3], mirror: 0,
        joints: [[-2294, -5115, -3592, 32083], [0, 0, -12637, 30232], [0, 0, -7459, 31907], [-257, -82, -13312, 29940], [0, 0, -18838, 26811], [0, 0, -9786, 31272], [247, 140, -13174, 30001], [0, 0, -18817, 26826], [0, 0, -9782, 31273], [58, -26, -12267, 30384], [0, 0, -17933, 27424], [0, 0, -9421, 31383], [-16, -19, -12649, 30227], [0, 0, -18167, 27270], [0, 0, -9529, 31351]] },
    // 222 wrap sealed left
    HandFit { centre: [0.0000000, 0.0000000, 0.0930000], offset: [0.03921518, 0.02722814, 0.00127220], axes: [1, 2, -3], mirror: 0,
        joints: [[-3054, -6686, -3170, 31774], [0, 0, -12868, 30134], [0, 0, -7579, 31878], [-229, -63, -11948, 30510], [0, 0, -18374, 27131], [0, 0, -9593, 31331], [247, 135, -12455, 30306], [0, 0, -18561, 27003], [0, 0, -9671, 31307], [40, -33, -11657, 30623], [0, 0, -17677, 27590], [0, 0, -9309, 31417], [-106, -38, -11903, 30528], [0, 0, -17820, 27497], [0, 0, -9372, 31398]] },
    // 222 wrap sealed right
    HandFit { centre: [0.0000000, 0.0000000, 0.0930000], offset: [0.03930047, 0.02704500, 0.00139528], axes: [1, 2, -3], mirror: 0,
        joints: [[-3032, -6798, -3158, 31754], [0, 0, -12874, 30132], [0, 0, -7580, 31878], [-225, -62, -11941, 30513], [0, 0, -18382, 27125], [0, 0, -9597, 31330], [243, 134, -12521, 30279], [0, 0, -18609, 26970], [0, 0, -9692, 31301], [47, -31, -11669, 30619], [0, 0, -17686, 27584], [0, 0, -9311, 31416], [-99, -36, -11859, 30546], [0, 0, -17814, 27502], [0, 0, -9370, 31399]] },
    // 223 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0243400], offset: [0.05441290, 0.03550760, -0.00056660], axes: [1, -2, 3], mirror: 1,
        joints: [[-3393, -11614, -2904, 30312], [0, 0, -11652, 30625], [0, 0, -5487, 32304], [62, 49, -7945, 31789], [0, 0, -14069, 29593], [0, 0, -7122, 31984], [79, 52, -8636, 31608], [0, 0, -14392, 29437], [0, 0, -7303, 31943], [-186, -127, -7159, 31975], [0, 0, -13460, 29875], [0, 0, -6958, 32020], [-107, -81, -8240, 31714], [0, 0, -14027, 29613], [0, 0, -7216, 31963]] },
    // 226 tray base left
    HandFit { centre: [0.0000000, 0.0100000, 0.0760000], offset: [0.03634298, 0.02863396, -0.00061349], axes: [3, -1, 2], mirror: 0,
        joints: [[589, 2113, 6222, 32096], [0, 0, -3492, 32580], [0, 0, -1675, 32724], [81, -667, -3086, 32614], [0, 0, -5590, 32287], [0, 0, -2924, 32636], [32, 162, -4623, 32439], [0, 0, -6330, 32150], [0, 0, -2868, 32641], [33, 402, -2989, 32628], [0, 0, -6099, 32194], [0, 0, -2992, 32630], [-90, 774, -2692, 32647], [0, 0, -5647, 32277], [0, 0, -2791, 32648]] },
    // 226 tray base right
    HandFit { centre: [0.0000000, 0.0100000, 0.0760000], offset: [0.03639693, 0.02871033, -0.00179998], axes: [3, -1, 2], mirror: 0,
        joints: [[1114, 2121, 6126, 32100], [0, 0, -3407, 32589], [0, 0, -1675, 32724], [182, -799, -2896, 32628], [0, 0, -5893, 32233], [0, 0, -3138, 32616], [35, 144, -4557, 32448], [0, 0, -6282, 32159], [0, 0, -2861, 32642], [50, 368, -3186, 32610], [0, 0, -5754, 32258], [0, 0, -2774, 32649], [-92, 774, -2773, 32640], [0, 0, -5652, 32276], [0, 0, -2797, 32647]] },
    // 301 round base left
    HandFit { centre: [-0.0259200, -0.0002600, 0.0320100], offset: [0.03591810, 0.03609060, 0.00361900], axes: [1, -2, 3], mirror: 1,
        joints: [[-1998, -11976, -5556, 29923], [0, 0, -6151, 32185], [0, 0, -7120, 31984], [88, 66, -9531, 31350], [0, 0, -14720, 29274], [0, 0, -7314, 31940], [172, -19, -9212, 31445], [0, 0, -14708, 29281], [0, 0, -7344, 31933], [-341, -360, -8813, 31556], [0, 0, -14198, 29531], [0, 0, -7152, 31977], [-335, -285, -11427, 30707], [0, 0, -15187, 29035], [0, 0, -7607, 31872]] },
    // 302 round base left
    HandFit { centre: [-0.0065100, 0.0003800, 0.0351700], offset: [0.05495828, 0.02754025, 0.00356577], axes: [1, -2, 3], mirror: 1,
        joints: [[-3018, -12874, -3986, 29714], [0, 0, -8511, 31642], [0, 0, -6542, 32107], [103, 74, -9865, 31247], [0, 0, -14558, 29356], [0, 0, -7170, 31973], [99, 59, -9872, 31244], [0, 0, -14547, 29361], [0, 0, -7188, 31969], [405, -665, -8946, 31513], [0, 0, -14046, 29604], [0, 0, -6919, 32028], [-329, -120, -10540, 31023], [0, 0, -14641, 29314], [0, 0, -7345, 31933]] },
    // 302 round base right
    HandFit { centre: [-0.0065100, 0.0003800, 0.0351700], offset: [0.05170946, 0.02683104, 0.00529919], axes: [1, -2, 3], mirror: 1,
        joints: [[-3345, -13235, -4265, 29481], [0, 0, -8701, 31591], [0, 0, -6553, 32105], [102, 72, -9979, 31210], [0, 0, -14644, 29313], [0, 0, -7204, 31965], [107, 66, -10132, 31161], [0, 0, -14696, 29286], [0, 0, -7262, 31952], [17, 16, -9362, 31401], [0, 0, -14133, 29562], [0, 0, -7056, 31998], [-256, -207, -10698, 30970], [0, 0, -14806, 29231], [0, 0, -7393, 31922]] },
    // 303 bar base left
    HandFit { centre: [-0.0063400, 0.0004200, 0.0170000], offset: [0.04348552, 0.02503357, -0.00854139], axes: [3, 2, 1], mirror: 1,
        joints: [[-2665, -6622, -855, 31969], [0, 0, -13225, 29979], [0, 0, -11530, 30671], [-85, -60, -10537, 31026], [0, 0, -16618, 28240], [0, 0, -8704, 31590], [16, 13, -10494, 31041], [0, 0, -16961, 28036], [0, 0, -8901, 31535], [-582, -254, -8875, 31536], [0, 0, -16114, 28531], [0, 0, -8405, 31671], [-2416, -490, -8178, 31634], [0, 0, -20698, 25402], [0, 0, -11670, 30618]] },
    // 303 bar base right
    HandFit { centre: [-0.0063400, 0.0004200, 0.0170000], offset: [0.04193037, 0.03887441, -0.00798024], axes: [3, 2, 1], mirror: 1,
        joints: [[-2409, -7418, -1382, 31795], [0, 0, -14063, 29596], [0, 0, -11649, 30626], [-157, -109, -12419, 30322], [0, 0, -17558, 27666], [0, 0, -9112, 31475], [-155, -80, -12736, 30190], [0, 0, -18190, 27255], [0, 0, -9448, 31375], [-331, -166, -11411, 30713], [0, 0, -17473, 27719], [0, 0, -9003, 31506], [-2067, -525, -9837, 31183], [0, 0, -20613, 25471], [0, 0, -11530, 30671]] },
    // 400 wrap base left
    HandFit { centre: [0.0001000, -0.0004500, 0.1266075], offset: [0.06558759, 0.04669430, -0.00000033], axes: [1, -2, 3], mirror: 1,
        joints: [[-2575, -12237, -2970, 30141], [0, 0, -10086, 31176], [0, 0, -5556, 32292], [51, 44, -5414, 32317], [0, 0, -11104, 30828], [0, 0, -5679, 32271], [93, 138, -6533, 32109], [0, 0, -11973, 30501], [0, 0, -6005, 32212], [-87, -308, -4426, 32465], [0, 0, -10557, 31020], [0, 0, -5509, 32301], [-622, -560, -3359, 32584], [0, 0, -10130, 31162], [0, 0, -5272, 32340]] },
    // 400 wrap base right
    HandFit { centre: [0.0001000, -0.0004500, 0.1266075], offset: [0.06567778, 0.04576161, -0.00000141], axes: [1, -2, 3], mirror: 1,
        joints: [[-2690, -12449, -2761, 30064], [0, 0, -10279, 31113], [0, 0, -5557, 32292], [50, 43, -5569, 32290], [0, 0, -11205, 30792], [0, 0, -5697, 32268], [95, 144, -6694, 32075], [0, 0, -12101, 30451], [0, 0, -6022, 32209], [-237, -372, -4657, 32431], [0, 0, -10312, 31102], [0, 0, -6014, 32210], [-613, -553, -3478, 32571], [0, 0, -10180, 31146], [0, 0, -5278, 32339]] },
    // 401 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0517650], offset: [0.06387643, 0.03740770, -0.00009158], axes: [1, -2, 3], mirror: 1,
        joints: [[-2697, -13193, -4858, 29475], [0, 0, -7103, 31988], [0, 0, -5488, 32304], [-17, -25, -7915, 31797], [0, 0, -12571, 30259], [0, 0, -6153, 32184], [-30, -23, -8840, 31552], [0, 0, -13182, 29999], [0, 0, -6446, 32127], [-42, -12, -7843, 31814], [0, 0, -12581, 30256], [0, 0, -6245, 32166], [87, 51, -8277, 31704], [0, 0, -12756, 30182], [0, 0, -6356, 32145]] },
    // 401 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0517650], offset: [0.06388245, 0.03741861, -0.00011880], axes: [1, -2, 3], mirror: 1,
        joints: [[-2712, -13182, -4844, 29480], [0, 0, -7090, 31991], [0, 0, -5489, 32304], [-17, -25, -7920, 31795], [0, 0, -12576, 30258], [0, 0, -6155, 32184], [-30, -23, -8845, 31551], [0, 0, -13186, 29997], [0, 0, -6448, 32126], [-43, -13, -7842, 31815], [0, 0, -12581, 30255], [0, 0, -6245, 32166], [88, 52, -8276, 31705], [0, 0, -12761, 30180], [0, 0, -6359, 32144]] },
    // 402 pack base left
    HandFit { centre: [-0.0401256, 0.0059500, -0.1096500], offset: [0.03487437, 0.03657289, 0.00035573], axes: [2, 1, 3], mirror: 1,
        joints: [[9920, -11098, -4622, 28822], [0, 0, -11176, 30802], [0, 0, -2088, 32700], [267, 188, -1166, 32745], [0, 0, -7835, 31816], [0, 0, -4122, 32507], [8, 20, -1740, 32721], [0, 0, -7781, 31830], [0, 0, -4156, 32502], [-39, -62, -1021, 32751], [0, 0, -7198, 31967], [0, 0, -3956, 32527], [-135, -215, -130, 32766], [0, 0, -6708, 32073], [0, 0, -3788, 32547]] },
    // 402 pack base right
    HandFit { centre: [-0.0401256, 0.0059500, -0.1096500], offset: [0.03606631, 0.03316331, -0.00016814], axes: [2, 1, 3], mirror: 1,
        joints: [[11191, -10077, -5569, 28564], [0, 0, -11541, 30667], [0, 0, -2106, 32699], [288, 206, -95, 32765], [0, 0, -7396, 31921], [0, 0, -3951, 32528], [5, 12, -943, 32753], [0, 0, -7418, 31916], [0, 0, -4013, 32520], [-73, -134, -258, 32766], [0, 0, -6837, 32046], [0, 0, -3810, 32545], [-135, -210, 176, 32766], [0, 0, -6586, 32098], [0, 0, -3737, 32553]] },
    // 403 pack base left
    HandFit { centre: [-0.0541306, -0.0004000, -0.0800000], offset: [0.02567924, 0.03311910, -0.00146754], axes: [2, 1, 3], mirror: 1,
        joints: [[-6408, 2852, -4840, 31639], [0, 0, 433, 32764], [0, 0, -15187, 29035], [535, 169, 153, 32762], [0, 0, -8006, 31774], [0, 0, -4214, 32495], [-13, -19, -172, 32767], [0, 0, -7363, 31929], [0, 0, -3970, 32526], [-54, -98, 751, 32758], [0, 0, -6560, 32104], [0, 0, -3687, 32559], [-7, -17, -1103, 32748], [0, 0, -7345, 31933], [0, 0, -4040, 32517]] },
    // 403 pack base right
    HandFit { centre: [-0.0541306, -0.0004000, -0.0800000], offset: [0.02541900, 0.03413425, -0.00163968], axes: [2, 1, 3], mirror: 1,
        joints: [[-6416, 1439, -4752, 31747], [0, 0, 217, 32766], [0, 0, -15271, 28991], [544, 178, 666, 32755], [0, 0, -7799, 31825], [0, 0, -4124, 32506], [-11, -25, -14, 32767], [0, 0, -7296, 31944], [0, 0, -3944, 32529], [-41, -60, 672, 32760], [0, 0, -6593, 32097], [0, 0, -3699, 32558], [-7, -12, -975, 32752], [0, 0, -7273, 31950], [0, 0, -4010, 32521]] },
    // 404 tray base left
    HandFit { centre: [-0.0006500, -0.0008000, -0.0215000], offset: [0.02677178, 0.02331429, -0.01070104], axes: [2, -3, 1], mirror: 1,
        joints: [[2195, -3530, 5884, 31965], [0, 0, -1942, 32709], [0, 0, -1452, 32735], [29, -599, -1944, 32704], [0, 0, -5232, 32347], [0, 0, -2548, 32668], [22, 52, -3154, 32615], [0, 0, -5835, 32243], [0, 0, -2802, 32647], [4, 387, -3382, 32590], [0, 0, -6012, 32211], [0, 0, -2894, 32639], [-47, 936, -2582, 32652], [0, 0, -5646, 32277], [0, 0, -2812, 32646]] },
    // 404 tray base right
    HandFit { centre: [-0.0006500, -0.0008000, -0.0215000], offset: [0.02414492, 0.02329281, -0.01068601], axes: [2, -3, 1], mirror: 1,
        joints: [[1550, -3790, 6644, 31824], [0, 0, -1896, 32712], [0, 0, -1452, 32735], [26, -599, -1845, 32710], [0, 0, -5156, 32359], [0, 0, -2526, 32669], [35, 55, -2897, 32639], [0, 0, -5698, 32268], [0, 0, -2766, 32650], [1, 348, -2490, 32670], [0, 0, -5568, 32291], [0, 0, -2739, 32652], [-39, 936, -2296, 32673], [0, 0, -5518, 32299], [0, 0, -2760, 32651]] },
    // 405 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1065050], offset: [0.06914650, 0.03765970, -0.00213880], axes: [1, -2, 3], mirror: 1,
        joints: [[-4043, -14433, -3762, 28894], [0, 0, -8346, 31686], [0, 0, -5552, 32293], [65, -112, -7032, 32003], [0, 0, -11641, 30630], [0, 0, -5644, 32277], [66, 112, -7629, 31866], [0, 0, -12160, 30427], [0, 0, -5985, 32216], [-54, -45, -6263, 32163], [0, 0, -11399, 30720], [0, 0, -5691, 32269], [-223, -193, -5506, 32300], [0, 0, -11001, 30865], [0, 0, -5549, 32294]] },
    // 406 wrap base left
    HandFit { centre: [-0.0001000, 0.0008500, 0.1307300], offset: [0.06791989, 0.03684780, 0.00002603], axes: [1, -2, 3], mirror: 1,
        joints: [[-3355, -14287, -4281, 28982], [0, 0, -7445, 31910], [0, 0, -5488, 32304], [-42, -65, -7616, 31870], [0, 0, -12025, 30481], [0, 0, -5861, 32239], [72, 121, -8111, 31747], [0, 0, -12473, 30300], [0, 0, -6165, 32182], [-46, -44, -6579, 32100], [0, 0, -11658, 30623], [0, 0, -5871, 32237], [-182, -148, -6061, 32201], [0, 0, -11314, 30752], [0, 0, -5692, 32269]] },
    // 406 wrap base right
    HandFit { centre: [-0.0001000, 0.0008500, 0.1307300], offset: [0.06784732, 0.03701464, 0.00005301], axes: [1, -2, 3], mirror: 1,
        joints: [[-3233, -14043, -4524, 29078], [0, 0, -7538, 31888], [0, 0, -5493, 32303], [-44, -68, -7721, 31844], [0, 0, -12083, 30458], [0, 0, -5886, 32234], [72, 122, -8241, 31713], [0, 0, -12548, 30269], [0, 0, -6196, 32176], [-40, -34, -6761, 32062], [0, 0, -11710, 30603], [0, 0, -5845, 32241], [-175, -142, -6193, 32176], [0, 0, -11386, 30725], [0, 0, -5718, 32264]] },
    // 407 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1287750], offset: [0.06571342, 0.04902830, 0.00000050], axes: [1, -2, 3], mirror: 1,
        joints: [[-2092, -12129, -2585, 30257], [0, 0, -11252, 30775], [0, 0, -6231, 32169], [40, 109, -4577, 32446], [0, 0, -11002, 30865], [0, 0, -6037, 32206], [98, 183, -5890, 32233], [0, 0, -11926, 30520], [0, 0, -5995, 32214], [-286, -302, -3472, 32580], [0, 0, -10683, 30977], [0, 0, -5636, 32279], [-342, -366, -2942, 32631], [0, 0, -10577, 31013], [0, 0, -5542, 32295]] },
    // 407 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1287750], offset: [0.06579349, 0.04944544, 0.00000050], axes: [1, -2, 3], mirror: 1,
        joints: [[-2030, -12069, -2609, 30284], [0, 0, -11107, 30827], [0, 0, -5833, 32244], [48, 57, -4577, 32446], [0, 0, -10767, 30948], [0, 0, -5560, 32292], [96, 176, -5764, 32255], [0, 0, -11854, 30548], [0, 0, -5958, 32221], [-289, -304, -3435, 32584], [0, 0, -10638, 30992], [0, 0, -5613, 32283], [-339, -362, -2947, 32630], [0, 0, -10548, 31023], [0, 0, -5542, 32295]] },
    // 408 wrap base left
    HandFit { centre: [0.0001000, 0.0000000, 0.1308425], offset: [0.06739402, 0.03819158, -0.00000150], axes: [1, -2, 3], mirror: 1,
        joints: [[-3111, -14092, -4405, 29086], [0, 0, -7370, 31928], [0, 0, -5215, 32349], [-21, -32, -7234, 31958], [0, 0, -11905, 30528], [0, 0, -5831, 32244], [116, 90, -7934, 31792], [0, 0, -12323, 30361], [0, 0, -6041, 32205], [-78, -68, -6378, 32140], [0, 0, -11440, 30705], [0, 0, -5699, 32268], [-174, -145, -5789, 32251], [0, 0, -11100, 30830], [0, 0, -5587, 32287]] },
    // 408 wrap base right
    HandFit { centre: [0.0001000, 0.0000000, 0.1308425], offset: [0.06700420, 0.03784230, -0.00000160], axes: [1, -2, 3], mirror: 1,
        joints: [[-3116, -14135, -4379, 29069], [0, 0, -7307, 31942], [0, 0, -5213, 32350], [-21, -32, -7283, 31947], [0, 0, -11924, 30520], [0, 0, -5848, 32241], [115, 90, -7976, 31781], [0, 0, -12335, 30357], [0, 0, -6053, 32203], [-72, -61, -6436, 32129], [0, 0, -11449, 30702], [0, 0, -5711, 32265], [-184, -156, -5781, 32252], [0, 0, -11093, 30832], [0, 0, -5582, 32288]] },
    // 409 wrap base left
    HandFit { centre: [0.0000500, -0.0000500, 0.1309000], offset: [0.06687404, 0.03795362, -0.00501326], axes: [1, -2, 3], mirror: 1,
        joints: [[-3550, -14183, -3924, 29061], [0, 0, -7367, 31928], [0, 0, -5061, 32374], [-6, -150, -7095, 31989], [0, 0, -11558, 30661], [0, 0, -5969, 32219], [3, 236, -7590, 31875], [0, 0, -12337, 30356], [0, 0, -6349, 32146], [-194, 116, -5992, 32214], [0, 0, -11358, 30735], [0, 0, -6159, 32183], [-209, -179, -5538, 32294], [0, 0, -10982, 30872], [0, 0, -5589, 32287]] },
    // 409 wrap base right
    HandFit { centre: [0.0000500, -0.0000500, 0.1309000], offset: [0.06812760, 0.03629280, -0.00576770], axes: [1, -2, 3], mirror: 1,
        joints: [[-3811, -14469, -4089, 28863], [0, 0, -7768, 31833], [0, 0, -5307, 32334], [-23, -29, -7452, 31908], [0, 0, -12031, 30478], [0, 0, -5926, 32227], [75, 132, -8081, 31755], [0, 0, -12471, 30301], [0, 0, -6181, 32179], [-63, -52, -6566, 32102], [0, 0, -11594, 30647], [0, 0, -5796, 32250], [-179, -150, -5893, 32232], [0, 0, -11222, 30786], [0, 0, -5650, 32276]] },
    // 410 wrap base left
    HandFit { centre: [0.0000500, -0.0005500, 0.0835975], offset: [0.06277284, 0.03669795, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3825, -13046, -3788, 29572], [0, 0, -9715, 31294], [0, 0, -5076, 32371], [46, 30, -7469, 31904], [0, 0, -12717, 30198], [0, 0, -6296, 32157], [69, 103, -8140, 31740], [0, 0, -13107, 30031], [0, 0, -6534, 32109], [-84, -66, -6659, 32083], [0, 0, -12217, 30404], [0, 0, -6179, 32179], [-338, -264, -5843, 32239], [0, 0, -11725, 30598], [0, 0, -5976, 32217]] },
    // 410 wrap base right
    HandFit { centre: [0.0000500, -0.0005500, 0.0835975], offset: [0.06266972, 0.03716968, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3856, -13115, -3727, 29545], [0, 0, -9680, 31305], [0, 0, -5068, 32373], [44, 28, -7618, 31869], [0, 0, -12799, 30164], [0, 0, -6330, 32150], [69, 104, -8265, 31707], [0, 0, -13177, 30001], [0, 0, -6560, 32104], [-79, -61, -6779, 32058], [0, 0, -12267, 30384], [0, 0, -6201, 32175], [-340, -266, -5876, 32233], [0, 0, -11730, 30596], [0, 0, -5981, 32217]] },
    // 411 wrap base left
    HandFit { centre: [0.0000500, -0.0007000, 0.0830875], offset: [0.06292958, 0.03597954, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3868, -13043, -3754, 29572], [0, 0, -9932, 31226], [0, 0, -5086, 32370], [30, 22, -7584, 31877], [0, 0, -12838, 30147], [0, 0, -6357, 32144], [73, 104, -8259, 31709], [0, 0, -13191, 29995], [0, 0, -6548, 32106], [-80, -62, -6771, 32060], [0, 0, -12298, 30372], [0, 0, -6207, 32174], [-336, -257, -5827, 32242], [0, 0, -11971, 30502], [0, 0, -6124, 32190]] },
    // 411 wrap base right
    HandFit { centre: [0.0000500, -0.0007000, 0.0830875], offset: [0.06281947, 0.03680669, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3957, -13198, -3573, 29514], [0, 0, -9965, 31215], [0, 0, -5085, 32370], [28, 21, -7688, 31852], [0, 0, -12867, 30135], [0, 0, -6375, 32141], [73, 105, -8348, 31686], [0, 0, -13223, 29981], [0, 0, -6569, 32102], [-77, -59, -6864, 32040], [0, 0, -12324, 30361], [0, 0, -6224, 32170], [-329, -255, -5984, 32213], [0, 0, -11802, 30568], [0, 0, -6015, 32210]] },
    // 412 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0559725], offset: [0.06125587, 0.03681949, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3959, -13029, -2568, 29693], [0, 0, -11843, 30552], [0, 0, -5892, 32233], [48, 51, -7344, 31933], [0, 0, -13026, 30067], [0, 0, -6428, 32130], [102, 75, -8116, 31746], [0, 0, -13270, 29960], [0, 0, -6578, 32100], [-82, -64, -6578, 32100], [0, 0, -12314, 30365], [0, 0, -6213, 32173], [-424, -323, -5576, 32285], [0, 0, -11782, 30575], [0, 0, -6017, 32210]] },
    // 412 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0559725], offset: [0.06117448, 0.03735086, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3825, -12915, -2768, 29742], [0, 0, -11198, 30794], [0, 0, -5892, 32233], [42, 40, -7313, 31940], [0, 0, -12887, 30127], [0, 0, -6392, 32138], [101, 74, -8039, 31765], [0, 0, -13213, 29985], [0, 0, -6565, 32103], [-86, -68, -6494, 32117], [0, 0, -12247, 30392], [0, 0, -6198, 32176], [-433, -331, -5473, 32302], [0, 0, -11704, 30605], [0, 0, -5996, 32214]] },
    // 413 wrap base left
    HandFit { centre: [0.0000000, -0.0006000, 0.0559725], offset: [0.06254186, 0.03634682, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3843, -13094, -3712, 29558], [0, 0, -9747, 31284], [0, 0, -5154, 32359], [18, 12, -7507, 31895], [0, 0, -12812, 30159], [0, 0, -6379, 32140], [74, 100, -8204, 31723], [0, 0, -13168, 30005], [0, 0, -6565, 32103], [-82, -64, -6707, 32073], [0, 0, -12258, 30388], [0, 0, -6200, 32175], [-345, -270, -5803, 32246], [0, 0, -11724, 30598], [0, 0, -5978, 32217]] },
    // 413 wrap base right
    HandFit { centre: [0.0000000, -0.0006000, 0.0559725], offset: [0.06264229, 0.03708731, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3872, -13136, -3650, 29543], [0, 0, -9771, 31276], [0, 0, -5153, 32359], [16, 10, -7605, 31872], [0, 0, -12836, 30148], [0, 0, -6396, 32137], [73, 100, -8277, 31704], [0, 0, -13197, 29992], [0, 0, -6578, 32100], [-80, -62, -6793, 32055], [0, 0, -12290, 30375], [0, 0, -6216, 32172], [-339, -265, -5896, 32229], [0, 0, -11757, 30585], [0, 0, -5996, 32214]] },
    // 414 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0922275], offset: [0.06784164, 0.03730133, -0.01165866], axes: [1, -2, 3], mirror: 1,
        joints: [[-2454, -14442, -2869, 29169], [0, 0, -11023, 30857], [0, 0, -7798, 31826], [58, 65, -8513, 31642], [0, 0, -12292, 30374], [0, 0, -5949, 32223], [492, 594, -8115, 31737], [0, 0, -11926, 30520], [0, 0, -5719, 32264], [-327, -427, -4642, 32432], [0, 0, -9849, 31252], [0, 0, -4940, 32392], [-1260, -1834, -1098, 32673], [0, 0, -7947, 31789], [0, 0, -4181, 32499]] },
    // 414 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0922275], offset: [0.06788566, 0.03715450, -0.01072442], axes: [1, -2, 3], mirror: 1,
        joints: [[-2510, -14433, -2817, 29174], [0, 0, -10970, 30876], [0, 0, -7757, 31835], [57, 71, -8494, 31647], [0, 0, -12288, 30376], [0, 0, -5944, 32223], [561, 669, -8095, 31739], [0, 0, -11957, 30508], [0, 0, -5735, 32261], [-309, -390, -4522, 32450], [0, 0, -9793, 31269], [0, 0, -4922, 32395], [-1255, -1815, -1042, 32676], [0, 0, -7905, 31799], [0, 0, -4163, 32501]] },
    // 415 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0042000], offset: [0.03211824, 0.03418548, -0.00608606], axes: [2, -3, 1], mirror: 1,
        joints: [[1318, -1394, 6880, 31979], [0, 0, -2739, 32652], [0, 0, -1558, 32730], [172, -382, -4286, 32483], [0, 0, -6600, 32096], [0, 0, -3121, 32618], [103, 170, -4371, 32474], [0, 0, -6669, 32081], [0, 0, -3154, 32615], [3, 317, -3560, 32571], [0, 0, -6285, 32159], [0, 0, -3035, 32626], [-68, 901, -2900, 32626], [0, 0, -6002, 32213], [0, 0, -2964, 32633]] },
    // 415 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0042000], offset: [0.03204894, 0.03482726, -0.00663951], axes: [2, -3, 1], mirror: 1,
        joints: [[1176, -1298, 7127, 31935], [0, 0, -2773, 32649], [0, 0, -1558, 32730], [172, -381, -4208, 32493], [0, 0, -6561, 32103], [0, 0, -3109, 32619], [109, 181, -4321, 32480], [0, 0, -6645, 32086], [0, 0, -3143, 32616], [2, 311, -3457, 32583], [0, 0, -6252, 32165], [0, 0, -3022, 32627], [-67, 901, -2850, 32630], [0, 0, -5985, 32216], [0, 0, -2957, 32633]] },
    // 416 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0040000], offset: [0.02487035, 0.02193283, -0.00589693], axes: [2, -3, 1], mirror: 1,
        joints: [[571, -192, 8322, 31687], [0, 0, -232, 32766], [0, 0, -1215, 32744], [17, -599, -1175, 32740], [0, 0, -4703, 32428], [0, 0, -2330, 32684], [4, 20, -1693, 32723], [0, 0, -4981, 32386], [0, 0, -2463, 32674], [-4, 324, -1675, 32723], [0, 0, -5034, 32378], [0, 0, -2506, 32671], [-10, 970, -1703, 32708], [0, 0, -5087, 32370], [0, 0, -2565, 32666]] },
    // 416 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0040000], offset: [0.02635642, 0.02199754, -0.00600124], axes: [2, -3, 1], mirror: 1,
        joints: [[775, 241, 8430, 31654], [0, 0, -225, 32766], [0, 0, -1215, 32744], [17, -596, -1168, 32741], [0, 0, -4693, 32429], [0, 0, -2329, 32684], [4, 21, -1888, 32713], [0, 0, -5067, 32373], [0, 0, -2503, 32671], [-3, 335, -2092, 32698], [0, 0, -5225, 32348], [0, 0, -2589, 32665], [-16, 970, -1904, 32697], [0, 0, -5179, 32355], [0, 0, -2603, 32663]] },
    // 417 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0040000], offset: [0.02465942, 0.02190378, -0.00594788], axes: [2, -3, 1], mirror: 1,
        joints: [[586, -157, 8331, 31684], [0, 0, -231, 32766], [0, 0, -1215, 32744], [19, -594, -1223, 32739], [0, 0, -4705, 32427], [0, 0, -2340, 32683], [5, 25, -2164, 32695], [0, 0, -5177, 32355], [0, 0, -2540, 32668], [-6, 324, -1859, 32713], [0, 0, -5106, 32367], [0, 0, -2537, 32669], [-13, 970, -1796, 32703], [0, 0, -5125, 32364], [0, 0, -2581, 32665]] },
    // 417 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0040000], offset: [0.02617736, 0.02212083, -0.00600700], axes: [2, -3, 1], mirror: 1,
        joints: [[762, 372, 8494, 31636], [0, 0, -17, 32767], [0, 0, -943, 32753], [26, -606, -1681, 32718], [0, 0, -4923, 32395], [0, 0, -2426, 32677], [5, 25, -2392, 32680], [0, 0, -5273, 32340], [0, 0, -2580, 32665], [-6, 329, -2079, 32699], [0, 0, -5205, 32351], [0, 0, -2579, 32665], [-16, 970, -1896, 32698], [0, 0, -5169, 32357], [0, 0, -2599, 32664]] },
    // 418 tray base left
    HandFit { centre: [0.0000000, 0.0000000, -0.0174000], offset: [0.01463439, 0.03355073, -0.01834823], axes: [2, -3, 1], mirror: 1,
        joints: [[-3129, -5421, 9809, 30631], [0, 0, 1334, 32740], [0, 0, -837, 32756], [182, -688, -5177, 32348], [0, 0, -6767, 32061], [0, 0, -3201, 32610], [111, 200, -6639, 32086], [0, 0, -7426, 31915], [0, 0, -3384, 32592], [51, 337, -4729, 32422], [0, 0, -6670, 32081], [0, 0, -3225, 32608], [-52, 930, -3244, 32593], [0, 0, -5942, 32224], [0, 0, -2936, 32635]] },
    // 418 tray base right
    HandFit { centre: [0.0000000, 0.0000000, -0.0174000], offset: [0.01587772, 0.03696787, -0.01668947], axes: [2, -3, 1], mirror: 1,
        joints: [[-3856, -8809, 9246, 29929], [0, 0, 666, 32760], [0, 0, -499, 32763], [266, -1003, -5295, 32320], [0, 0, -6761, 32062], [0, 0, -3120, 32618], [155, 66, -6361, 32143], [0, 0, -7290, 31946], [0, 0, -3409, 32589], [297, 495, -4373, 32469], [0, 0, -6493, 32117], [0, 0, -3114, 32619], [-49, 930, -3132, 32604], [0, 0, -5890, 32233], [0, 0, -2913, 32637]] },
    // 419 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0060000], offset: [0.02045475, 0.03683895, -0.01252754], axes: [2, -3, 1], mirror: 1,
        joints: [[2925, -5709, 4370, 31834], [0, 0, -2291, 32687], [0, 0, -1449, 32735], [298, -288, -5861, 32236], [0, 0, -7419, 31916], [0, 0, -3482, 32581], [126, 288, -5557, 32291], [0, 0, -7110, 31986], [0, 0, -3255, 32605], [19, 339, -4090, 32509], [0, 0, -6356, 32145], [0, 0, -3002, 32629], [-69, 890, -3018, 32616], [0, 0, -5834, 32243], [0, 0, -2828, 32645]] },
    // 419 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0060000], offset: [0.02047933, 0.03667573, -0.01274443], axes: [2, -3, 1], mirror: 1,
        joints: [[2907, -5576, 4480, 31844], [0, 0, -2295, 32687], [0, 0, -1449, 32735], [303, -278, -5909, 32227], [0, 0, -7419, 31916], [0, 0, -3477, 32582], [127, 290, -5587, 32286], [0, 0, -7116, 31985], [0, 0, -3256, 32605], [17, 335, -4079, 32510], [0, 0, -6348, 32146], [0, 0, -2998, 32630], [-69, 890, -3012, 32616], [0, 0, -5831, 32244], [0, 0, -2827, 32645]] },
    // 420 pack base left
    HandFit { centre: [-0.0554668, 0.0002500, -0.1067500], offset: [0.02999197, 0.04144354, -0.00152667], axes: [2, 1, 3], mirror: 1,
        joints: [[11476, -11473, -4520, 28106], [0, 0, -15290, 28981], [0, 0, -15659, 28783], [506, 217, 189, 32762], [0, 0, -7113, 31986], [0, 0, -3796, 32546], [-32, -83, -977, 32752], [0, 0, -7189, 31969], [0, 0, -3875, 32537], [-42, -86, -647, 32760], [0, 0, -6773, 32059], [0, 0, -3763, 32550], [-75, -160, -818, 32756], [0, 0, -6905, 32031], [0, 0, -3785, 32548]] },
    // 420 pack base right
    HandFit { centre: [-0.0554668, 0.0002500, -0.1067500], offset: [0.02623697, 0.03344723, -0.00097083], axes: [2, 1, 3], mirror: 1,
        joints: [[11565, -11996, -4733, 27814], [0, 0, -13976, 29637], [0, 0, -14886, 29191], [490, 215, -128, 32762], [0, 0, -7248, 31955], [0, 0, -3867, 32538], [-37, -91, -643, 32761], [0, 0, -7083, 31992], [0, 0, -3833, 32542], [-29, -46, -504, 32763], [0, 0, -6842, 32045], [0, 0, -3785, 32548], [-88, -163, 57, 32766], [0, 0, -6518, 32112], [0, 0, -3690, 32559]] },
    // 421 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0060000], offset: [0.02847758, 0.03726077, 0.00425722], axes: [2, -3, 1], mirror: 1,
        joints: [[149, 778, 8039, 31756], [0, 0, -3098, 32620], [0, 0, -1654, 32725], [77, -585, -3653, 32557], [0, 0, -6088, 32197], [0, 0, -2838, 32644], [336, 1017, -5933, 32208], [0, 0, -7092, 31990], [0, 0, -3113, 32619], [3, 337, -3014, 32626], [0, 0, -5871, 32237], [0, 0, -2832, 32644], [-48, 907, -2401, 32666], [0, 0, -5645, 32277], [0, 0, -2796, 32647]] },
    // 421 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0060000], offset: [0.02867920, 0.03726052, 0.00190826], axes: [2, -3, 1], mirror: 1,
        joints: [[136, 635, 7879, 31799], [0, 0, -3096, 32620], [0, 0, -1654, 32725], [59, -572, -3546, 32569], [0, 0, -5971, 32218], [0, 0, -2794, 32648], [190, 721, -6260, 32155], [0, 0, -7376, 31926], [0, 0, -3185, 32612], [-20, 283, -3155, 32613], [0, 0, -5896, 32232], [0, 0, -2844, 32643], [-51, 907, -2498, 32659], [0, 0, -5650, 32276], [0, 0, -2797, 32647]] },
    // 422 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0060000], offset: [0.02534188, 0.02480664, -0.00523710], axes: [2, -3, 1], mirror: 1,
        joints: [[2828, -4561, 4300, 32037], [0, 0, -2553, 32667], [0, 0, -1589, 32728], [217, -294, -2482, 32671], [0, 0, -5858, 32239], [0, 0, -2919, 32637], [29, 51, -1786, 32718], [0, 0, -5194, 32353], [0, 0, -2581, 32665], [-55, 139, -2933, 32635], [0, 0, -5708, 32266], [0, 0, -2798, 32647], [-37, 933, -2744, 32639], [0, 0, -5755, 32258], [0, 0, -2869, 32641]] },
    // 422 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0060000], offset: [0.02620168, 0.02070316, -0.01143400], axes: [2, -3, 1], mirror: 1,
        joints: [[2185, -1644, 7109, 31869], [0, 0, -2364, 32682], [0, 0, -1589, 32728], [774, 922, -5392, 32298], [0, 0, -6386, 32139], [0, 0, -3003, 32629], [58, -27, -1840, 32715], [0, 0, -5407, 32318], [0, 0, -2838, 32644], [-32, 289, -2891, 32638], [0, 0, -7300, 31943], [0, 0, -3794, 32547], [-43, 932, -2962, 32619], [0, 0, -6036, 32206], [0, 0, -2990, 32630]] },
    // 423 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0423300], offset: [0.06601188, 0.04024959, 0.00106340], axes: [1, -2, 3], mirror: 1,
        joints: [[-3734, -13851, -2993, 29307], [0, 0, -10315, 31101], [0, 0, -5247, 32344], [36, 27, -6643, 32087], [0, 0, -11669, 30619], [0, 0, -5698, 32268], [98, 80, -7327, 31937], [0, 0, -11928, 30519], [0, 0, -5843, 32242], [-54, -44, -5933, 32225], [0, 0, -11092, 30833], [0, 0, -5518, 32299], [-306, -294, -4807, 32410], [0, 0, -10445, 31058], [0, 0, -5293, 32337]] },
    // 423 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0423300], offset: [0.06568195, 0.04056458, 0.00106340], axes: [1, -2, 3], mirror: 1,
        joints: [[-3656, -13831, -3090, 29316], [0, 0, -10409, 31070], [0, 0, -5267, 32341], [38, 28, -6575, 32100], [0, 0, -11621, 30637], [0, 0, -5687, 32270], [97, 79, -7270, 31950], [0, 0, -11887, 30535], [0, 0, -5834, 32244], [-56, -47, -5871, 32237], [0, 0, -11042, 30851], [0, 0, -5505, 32301], [-314, -302, -4710, 32424], [0, 0, -10374, 31081], [0, 0, -5274, 32340]] },
    // 424 pack base left
    HandFit { centre: [-0.0404413, 0.0012500, -0.1089000], offset: [0.03258305, 0.03408669, 0.00046942], axes: [2, 1, 3], mirror: 1,
        joints: [[11737, -11669, -5182, 27801], [0, 0, -11043, 30850], [0, 0, -12731, 30193], [393, 300, -942, 32750], [0, 0, -8139, 31740], [0, 0, -4214, 32495], [7, 1, -1813, 32717], [0, 0, -7908, 31798], [0, 0, -4147, 32504], [-52, -78, -1254, 32743], [0, 0, -7374, 31926], [0, 0, -4012, 32520], [-188, -277, -482, 32762], [0, 0, -6876, 32037], [0, 0, -3830, 32542]] },
    // 424 pack base right
    HandFit { centre: [-0.0404413, 0.0012500, -0.1089000], offset: [0.03354378, 0.03333967, 0.00002292], axes: [2, 1, 3], mirror: 1,
        joints: [[12044, -11421, -5442, 27723], [0, 0, -11419, 30713], [0, 0, -12888, 30126], [380, 252, -350, 32762], [0, 0, -7854, 31812], [0, 0, -4095, 32510], [6, -2, -1298, 32741], [0, 0, -7653, 31861], [0, 0, -4041, 32517], [-77, -128, -541, 32762], [0, 0, -7023, 32005], [0, 0, -3872, 32537], [-180, -260, -430, 32763], [0, 0, -6858, 32041], [0, 0, -3820, 32544]] },
    // 425 bar base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0250500], offset: [0.04887638, 0.03854781, -0.01656562], axes: [3, 2, 1], mirror: 1,
        joints: [[-3502, -11037, -803, 30642], [0, 0, -13367, 29917], [0, 0, -9253, 31433], [177, 112, -6513, 32112], [0, 0, -13598, 29812], [0, 0, -7120, 31984], [17, 10, -7243, 31956], [0, 0, -13952, 29648], [0, 0, -7276, 31949], [-326, -244, -5510, 32298], [0, 0, -12858, 30139], [0, 0, -6840, 32045], [-943, -755, -4398, 32448], [0, 0, -12256, 30389], [0, 0, -6562, 32103]] },
    // 425 bar base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0250500], offset: [0.04819821, 0.03758292, -0.01646582], axes: [3, 2, 1], mirror: 1,
        joints: [[-3278, -11053, -1055, 30654], [0, 0, -13554, 29832], [0, 0, -9286, 31424], [179, 116, -6457, 32124], [0, 0, -13681, 29774], [0, 0, -7142, 31979], [20, 13, -7361, 31930], [0, 0, -14046, 29604], [0, 0, -7309, 31941], [-313, -235, -5764, 32254], [0, 0, -13029, 30065], [0, 0, -6888, 32035], [-943, -756, -4433, 32443], [0, 0, -12280, 30379], [0, 0, -6570, 32102]] },
    // 426 tray base left
    HandFit { centre: [0.0000000, -0.0007500, -0.0189000], offset: [0.02551360, 0.03123552, -0.01266437], axes: [2, -3, 1], mirror: 1,
        joints: [[2143, -3768, 6348, 31853], [0, 0, -2155, 32696], [0, 0, -1463, 32734], [54, -650, -4408, 32463], [0, 0, -6818, 32050], [0, 0, -3259, 32604], [82, 126, -4920, 32395], [0, 0, -7034, 32003], [0, 0, -3323, 32598], [7, 367, -3587, 32568], [0, 0, -6337, 32148], [0, 0, -3067, 32623], [-33, 955, -2869, 32627], [0, 0, -5989, 32215], [0, 0, -2962, 32633]] },
    // 426 tray base right
    HandFit { centre: [0.0000000, -0.0007500, -0.0189000], offset: [0.02734969, 0.03289818, -0.01311957], axes: [2, -3, 1], mirror: 1,
        joints: [[2160, -3250, 6638, 31849], [0, 0, -2164, 32695], [0, 0, -1463, 32734], [60, -660, -4768, 32411], [0, 0, -6912, 32030], [0, 0, -3282, 32602], [93, 152, -4943, 32392], [0, 0, -7035, 32003], [0, 0, -3324, 32598], [95, 370, -3743, 32550], [0, 0, -6441, 32128], [0, 0, -3108, 32619], [-36, 955, -2955, 32620], [0, 0, -6048, 32204], [0, 0, -2986, 32631]] },
    // 427 tray base left
    HandFit { centre: [-0.0004500, -0.0015500, -0.0573000], offset: [0.03269561, 0.04359259, -0.00837976], axes: [2, -3, 1], mirror: 1,
        joints: [[2759, -2870, 3758, 32306], [0, 0, -2778, 32649], [0, 0, -1526, 32731], [105, -688, -5858, 32232], [0, 0, -7236, 31958], [0, 0, -3202, 32610], [-290, 1029, -7296, 31927], [0, 0, -6507, 32114], [0, 0, -3289, 32601], [44, 241, -5406, 32317], [0, 0, -6541, 32107], [0, 0, -3160, 32614], [-122, 808, -3692, 32548], [0, 0, -6151, 32185], [0, 0, -2978, 32631]] },
    // 427 tray base right
    HandFit { centre: [-0.0004500, -0.0015500, -0.0573000], offset: [0.03263093, 0.04340010, -0.00868101], axes: [2, -3, 1], mirror: 1,
        joints: [[2815, -2193, 3418, 32392], [0, 0, -2801, 32647], [0, 0, -1526, 32731], [63, -719, -6024, 32200], [0, 0, -7187, 31969], [0, 0, -3224, 32608], [43, 448, -7022, 32003], [0, 0, -7584, 31877], [0, 0, -3313, 32599], [47, 455, -5171, 32353], [0, 0, -6817, 32050], [0, 0, -3114, 32619], [-120, 808, -3612, 32557], [0, 0, -6144, 32186], [0, 0, -2976, 32632]] },
    // 428 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1045925], offset: [0.05853556, 0.03418252, -0.00224967], axes: [1, -2, 3], mirror: 1,
        joints: [[-3643, -12419, -3641, 29882], [0, 0, -9825, 31259], [0, 0, -5812, 32247], [-6, 4, -8220, 31719], [0, 0, -13791, 29724], [0, 0, -6972, 32017], [85, 57, -8751, 31577], [0, 0, -13996, 29628], [0, 0, -7052, 31999], [-89, -60, -7438, 31911], [0, 0, -13230, 29977], [0, 0, -6737, 32067], [-409, -295, -6558, 32100], [0, 0, -12805, 30161], [0, 0, -6584, 32099]] },
    // 428 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1045925], offset: [0.05847866, 0.03414303, -0.00222760], axes: [1, -2, 3], mirror: 1,
        joints: [[-3640, -12427, -3647, 29878], [0, 0, -9816, 31262], [0, 0, -5811, 32248], [-6, 4, -8223, 31718], [0, 0, -13793, 29722], [0, 0, -6973, 32016], [85, 58, -8754, 31576], [0, 0, -13998, 29627], [0, 0, -7053, 31999], [-89, -60, -7442, 31911], [0, 0, -13233, 29976], [0, 0, -6737, 32067], [-410, -295, -6556, 32101], [0, 0, -12803, 30162], [0, 0, -6584, 32099]] },
    // 429 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1314375], offset: [0.06733514, 0.03812880, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3134, -14092, -4385, 29087], [0, 0, -7391, 31923], [0, 0, -5224, 32348], [-20, -32, -7240, 31957], [0, 0, -11912, 30525], [0, 0, -5834, 32244], [116, 90, -7940, 31790], [0, 0, -12330, 30359], [0, 0, -6043, 32205], [-79, -67, -6386, 32139], [0, 0, -11451, 30701], [0, 0, -5704, 32267], [-175, -143, -5790, 32251], [0, 0, -11105, 30828], [0, 0, -5590, 32287]] },
    // 429 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1314375], offset: [0.06700917, 0.03814964, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3081, -14037, -4458, 29108], [0, 0, -6964, 32018], [0, 0, -5222, 32348], [-24, -39, -7269, 31951], [0, 0, -11843, 30552], [0, 0, -5832, 32244], [114, 89, -7939, 31790], [0, 0, -12308, 30367], [0, 0, -6049, 32204], [-74, -62, -6395, 32137], [0, 0, -11417, 30714], [0, 0, -5707, 32266], [-188, -158, -5743, 32259], [0, 0, -11069, 30841], [0, 0, -5579, 32289]] },
    // 430 wrap base left
    HandFit { centre: [-0.0000500, -0.0004500, 0.1307725], offset: [0.07057763, 0.03666432, -0.00008230], axes: [1, -2, 3], mirror: 1,
        joints: [[-3670, -14370, -4410, 28883], [0, 0, -8101, 31750], [0, 0, -5310, 32334], [-37, -33, -7535, 31889], [0, 0, -12107, 30448], [0, 0, -5919, 32228], [113, 92, -8200, 31724], [0, 0, -12495, 30291], [0, 0, -6123, 32190], [-54, -44, -6719, 32071], [0, 0, -11681, 30614], [0, 0, -5832, 32244], [-100, -78, -6462, 32123], [0, 0, -11512, 30678], [0, 0, -5774, 32254]] },
    // 430 wrap base right
    HandFit { centre: [-0.0000500, -0.0004500, 0.1307725], offset: [0.07121452, 0.03695187, -0.00008230], axes: [1, -2, 3], mirror: 1,
        joints: [[-3738, -14501, -4260, 28832], [0, 0, -8133, 31742], [0, 0, -5334, 32330], [-39, -35, -7647, 31862], [0, 0, -12198, 30412], [0, 0, -5957, 32221], [113, 93, -8291, 31700], [0, 0, -12576, 30258], [0, 0, -6143, 32186], [-53, -43, -6818, 32050], [0, 0, -11763, 30583], [0, 0, -5852, 32240], [-134, -47, -6493, 32117], [0, 0, -11900, 30530], [0, 0, -6164, 32182]] },
    // 431 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1307725], offset: [0.06696218, 0.03798010, -0.00000450], axes: [1, -2, 3], mirror: 1,
        joints: [[-4169, -14208, -2726, 29103], [0, 0, -10568, 31016], [0, 0, -5466, 32308], [21, 27, -6951, 32021], [0, 0, -12001, 30490], [0, 0, -5871, 32237], [102, 81, -7663, 31858], [0, 0, -12273, 30382], [0, 0, -6020, 32209], [-40, -34, -6295, 32157], [0, 0, -11481, 30690], [0, 0, -5721, 32264], [-253, -217, -5401, 32317], [0, 0, -10993, 30868], [0, 0, -5535, 32296]] },
    // 431 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1307725], offset: [0.06705084, 0.03793668, -0.00000450], axes: [1, -2, 3], mirror: 1,
        joints: [[-4156, -14152, -2756, 29130], [0, 0, -10592, 31008], [0, 0, -5470, 32307], [19, 25, -6944, 32023], [0, 0, -11979, 30499], [0, 0, -5872, 32237], [100, 79, -7630, 31866], [0, 0, -12252, 30390], [0, 0, -6012, 32211], [-41, -35, -6283, 32159], [0, 0, -11464, 30696], [0, 0, -5718, 32264], [-249, -213, -5425, 32313], [0, 0, -10993, 30868], [0, 0, -5542, 32295]] },
    // 432 wrap base left
    HandFit { centre: [-0.0007000, -0.0006000, 0.0558000], offset: [0.05951664, 0.03813711, -0.00000010], axes: [1, -2, 3], mirror: 1,
        joints: [[-3258, -12952, -2800, 29790], [0, 0, -10890, 30904], [0, 0, -6346, 32147], [39, 28, -7075, 31994], [0, 0, -12623, 30238], [0, 0, -6290, 32158], [95, 69, -7798, 31825], [0, 0, -12985, 30084], [0, 0, -6482, 32119], [-98, -79, -6245, 32166], [0, 0, -12002, 30490], [0, 0, -6086, 32197], [-458, -369, -5167, 32352], [0, 0, -11347, 30740], [0, 0, -5805, 32249]] },
    // 432 wrap base right
    HandFit { centre: [-0.0007000, -0.0006000, 0.0558000], offset: [0.05983515, 0.03910031, -0.00000010], axes: [1, -2, 3], mirror: 1,
        joints: [[-2314, -13678, -3522, 29476], [0, 0, -11204, 30792], [0, 0, -6268, 32162], [35, 21, -7193, 31968], [0, 0, -12616, 30241], [0, 0, -6295, 32157], [95, 70, -7896, 31801], [0, 0, -13039, 30061], [0, 0, -6503, 32115], [-95, -75, -6340, 32148], [0, 0, -12048, 30472], [0, 0, -6112, 32192], [-450, -364, -5285, 32333], [0, 0, -11410, 30716], [0, 0, -5834, 32244]] },
    // 433 wrap base left
    HandFit { centre: [0.0000000, -0.0006000, 0.0559725], offset: [0.06246910, 0.03630177, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3836, -13123, -3679, 29550], [0, 0, -9960, 31217], [0, 0, -5024, 32380], [40, 26, -7551, 31885], [0, 0, -12795, 30166], [0, 0, -6321, 32152], [73, 105, -8214, 31720], [0, 0, -13164, 30006], [0, 0, -6555, 32105], [-81, -63, -6709, 32073], [0, 0, -12254, 30389], [0, 0, -6194, 32176], [-346, -271, -5798, 32247], [0, 0, -11715, 30601], [0, 0, -5974, 32218]] },
    // 433 wrap base right
    HandFit { centre: [0.0000000, -0.0006000, 0.0559725], offset: [0.06258319, 0.03704075, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3866, -13168, -3616, 29534], [0, 0, -9979, 31211], [0, 0, -5023, 32380], [39, 25, -7633, 31865], [0, 0, -12829, 30151], [0, 0, -6346, 32147], [72, 105, -8285, 31702], [0, 0, -13198, 29992], [0, 0, -6570, 32101], [-79, -61, -6796, 32054], [0, 0, -12288, 30376], [0, 0, -6212, 32173], [-340, -266, -5900, 32229], [0, 0, -11755, 30586], [0, 0, -5994, 32214]] },
    // 434 wrap base left
    HandFit { centre: [0.0000500, -0.0005500, 0.0559725], offset: [0.06256048, 0.03650146, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3830, -13074, -3786, 29559], [0, 0, -9667, 31309], [0, 0, -5074, 32372], [45, 29, -7538, 31888], [0, 0, -12767, 30177], [0, 0, -6305, 32155], [70, 104, -8199, 31724], [0, 0, -13145, 30015], [0, 0, -6545, 32107], [-81, -63, -6697, 32075], [0, 0, -12235, 30397], [0, 0, -6184, 32178], [-345, -270, -5789, 32249], [0, 0, -11698, 30608], [0, 0, -5963, 32220]] },
    // 434 wrap base right
    HandFit { centre: [0.0000500, -0.0005500, 0.0559725], offset: [0.06267024, 0.03716835, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3858, -13114, -3727, 29545], [0, 0, -9680, 31305], [0, 0, -5070, 32372], [44, 28, -7618, 31869], [0, 0, -12800, 30164], [0, 0, -6330, 32150], [69, 104, -8265, 31707], [0, 0, -13177, 30001], [0, 0, -6560, 32104], [-79, -61, -6779, 32058], [0, 0, -12267, 30384], [0, 0, -6201, 32175], [-340, -266, -5877, 32233], [0, 0, -11730, 30596], [0, 0, -5981, 32217]] },
    // 435 tray base left
    HandFit { centre: [0.0000000, -0.0004000, 0.0036000], offset: [0.02497870, 0.02594868, -0.00233159], axes: [2, -3, 1], mirror: 1,
        joints: [[-912, 1727, 9990, 31146], [0, 0, -2645, 32660], [0, 0, -1580, 32729], [230, -256, -3998, 32520], [0, 0, -6486, 32119], [0, 0, -3090, 32621], [-421, -2008, -6723, 32004], [0, 0, -7238, 31958], [0, 0, -3330, 32597], [901, 2756, -6776, 31927], [0, 0, -4480, 32459], [0, 0, -1128, 32748], [-62, 958, -3887, 32521], [0, 0, -5956, 32221], [0, 0, -2936, 32635]] },
    // 435 tray base right
    HandFit { centre: [0.0000000, -0.0004000, 0.0036000], offset: [0.02301133, 0.03280178, -0.00209457], axes: [2, -3, 1], mirror: 1,
        joints: [[151, 145, 7625, 31867], [0, 0, -2587, 32665], [0, 0, -1580, 32729], [-617, -1004, -4274, 32466], [0, 0, -6428, 32130], [0, 0, -3655, 32563], [-45, 163, -8270, 31706], [0, 0, -6375, 32141], [0, 0, -3048, 32625], [85, 571, -4656, 32429], [0, 0, -5932, 32226], [0, 0, -2899, 32638], [-139, 714, -2649, 32652], [0, 0, -5422, 32315], [0, 0, -2749, 32651]] },
    // 436 tray base left
    HandFit { centre: [0.0000000, 0.0000000, -0.0172000], offset: [0.02623206, 0.03225221, -0.01178789], axes: [2, -3, 1], mirror: 1,
        joints: [[1364, -3383, 7111, 31777], [0, 0, -2035, 32704], [0, 0, -1466, 32734], [61, -644, -4194, 32491], [0, 0, -6526, 32110], [0, 0, -3104, 32620], [96, 173, -4546, 32450], [0, 0, -6714, 32072], [0, 0, -3155, 32615], [342, 210, -2959, 32631], [0, 0, -6214, 32172], [0, 0, -3174, 32613], [-50, 923, -2661, 32646], [0, 0, -5818, 32246], [0, 0, -2887, 32640]] },
    // 436 tray base right
    HandFit { centre: [0.0000000, 0.0000000, -0.0172000], offset: [0.02672727, 0.03258490, -0.01206839], axes: [2, -3, 1], mirror: 1,
        joints: [[1358, -3228, 7258, 31761], [0, 0, -2039, 32703], [0, 0, -1466, 32734], [70, -625, -4292, 32479], [0, 0, -6502, 32115], [0, 0, -3065, 32623], [71, 115, -4326, 32480], [0, 0, -6571, 32101], [0, 0, -3106, 32619], [0, 345, -3244, 32604], [0, 0, -6067, 32200], [0, 0, -2959, 32633], [-51, 923, -2682, 32644], [0, 0, -5826, 32245], [0, 0, -2891, 32639]] },
    // 437 pack base left
    HandFit { centre: [-0.0567967, -0.0000500, -0.1162000], offset: [0.02592992, 0.03624222, -0.00018579], axes: [2, 1, 3], mirror: 1,
        joints: [[10624, -9363, -4771, 29161], [0, 0, -14235, 29513], [0, 0, -3734, 32554], [157, 64, 49, 32767], [0, 0, -6359, 32144], [0, 0, -3485, 32581], [3, 19, -954, 32753], [0, 0, -6726, 32069], [0, 0, -3694, 32558], [-26, -59, -439, 32764], [0, 0, -6443, 32127], [0, 0, -3617, 32567], [-118, -210, 517, 32762], [0, 0, -5969, 32219], [0, 0, -3453, 32585]] },
    // 437 pack base right
    HandFit { centre: [-0.0567967, -0.0000500, -0.1162000], offset: [0.02849830, 0.03437356, -0.00078459], axes: [2, 1, 3], mirror: 1,
        joints: [[11814, -7688, -5513, 29062], [0, 0, -14448, 29410], [0, 0, -3574, 32571], [148, 57, -420, 32764], [0, 0, -6670, 32081], [0, 0, -3612, 32567], [-5, -17, -907, 32754], [0, 0, -6727, 32069], [0, 0, -3671, 32561], [-34, -74, -572, 32762], [0, 0, -6522, 32111], [0, 0, -3629, 32565], [-96, -166, -130, 32766], [0, 0, -6338, 32148], [0, 0, -3591, 32570]] },
    // 438 pack base left
    HandFit { centre: [-0.0595365, -0.0000500, -0.0752500], offset: [0.03262294, 0.03326948, -0.02345022], axes: [2, 1, 3], mirror: 1,
        joints: [[12706, -4921, 2158, 29721], [0, 0, -5379, 32322], [0, 0, -14405, 29431], [-2, -9, -1254, 32743], [0, 0, -6851, 32043], [0, 0, -3672, 32561], [-2, -6, -1021, 32751], [0, 0, -6782, 32057], [0, 0, -3664, 32562], [-44, -107, -701, 32759], [0, 0, -6706, 32073], [0, 0, -3678, 32560], [-37, -31, -1855, 32714], [0, 0, -7389, 31923], [0, 0, -3990, 32523]] },
    // 438 pack base right
    HandFit { centre: [-0.0595365, -0.0000500, -0.0752500], offset: [0.02904955, 0.03479777, -0.02172226], axes: [2, 1, 3], mirror: 1,
        joints: [[13176, -4607, -15, 29645], [0, 0, -10140, 31159], [0, 0, -13015, 30071], [4, -9, -947, 32753], [0, 0, -6634, 32088], [0, 0, -3646, 32564], [-17, -58, -440, 32764], [0, 0, -6425, 32131], [0, 0, -3575, 32571], [-58, -135, -143, 32766], [0, 0, -6348, 32146], [0, 0, -3596, 32569], [-39, -44, -1505, 32732], [0, 0, -7099, 31989], [0, 0, -3954, 32528]] },
    // 439 pack base left
    HandFit { centre: [-0.0595366, -0.0000500, -0.0752500], offset: [0.02917082, 0.03326810, -0.02314569], axes: [2, 1, 3], mirror: 1,
        joints: [[12377, -4308, 2646, 29915], [0, 0, -6705, 32074], [0, 0, -13931, 29658], [15, 44, -669, 32760], [0, 0, -6497, 32116], [0, 0, -3578, 32571], [-8, -20, -527, 32763], [0, 0, -6472, 32121], [0, 0, -3580, 32571], [-39, -130, -222, 32766], [0, 0, -6392, 32137], [0, 0, -3591, 32570], [-58, -73, -1051, 32750], [0, 0, -6888, 32035], [0, 0, -3851, 32540]] },
    // 439 pack base right
    HandFit { centre: [-0.0595366, -0.0000500, -0.0752500], offset: [0.03120744, 0.03318298, -0.02166669], axes: [2, 1, 3], mirror: 1,
        joints: [[12439, -4900, 726, 29906], [0, 0, -8132, 31742], [0, 0, -13153, 30011], [-7, -20, -1335, 32740], [0, 0, -6843, 32044], [0, 0, -3691, 32558], [-7, -16, -749, 32758], [0, 0, -6607, 32094], [0, 0, -3616, 32567], [-36, -129, -502, 32763], [0, 0, -6568, 32102], [0, 0, -3635, 32565], [-44, -62, -1961, 32708], [0, 0, -7378, 31926], [0, 0, -4012, 32521]] },
    // 440 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0967700], offset: [0.08302424, 0.04756054, -0.00000010], axes: [1, -2, 3], mirror: 1,
        joints: [[-2376, -13169, -3192, 29739], [0, 0, -9599, 31330], [0, 0, -5465, 32308], [4, -12, -5367, 32324], [0, 0, -10256, 31121], [0, 0, -5080, 32371], [98, 86, -6310, 32153], [0, 0, -10899, 30901], [0, 0, -5362, 32325], [-90, -95, -4591, 32444], [0, 0, -9926, 31227], [0, 0, -5006, 32382], [-452, -450, -3332, 32591], [0, 0, -9178, 31455], [0, 0, -4671, 32432]] },
    // 440 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0967700], offset: [0.08284178, 0.04750511, -0.00000010], axes: [1, -2, 3], mirror: 1,
        joints: [[-2347, -13122, -3250, 29756], [0, 0, -9171, 31458], [0, 0, -5439, 32312], [0, -19, -5409, 32317], [0, 0, -10198, 31140], [0, 0, -5068, 32373], [99, 87, -6337, 32148], [0, 0, -10906, 30899], [0, 0, -5372, 32324], [-89, -94, -4614, 32440], [0, 0, -9937, 31224], [0, 0, -5012, 32381], [-459, -458, -3257, 32598], [0, 0, -9124, 31471], [0, 0, -4655, 32435]] },
    // 441 wrap base left
    HandFit { centre: [0.0000500, 0.0000000, 0.1301775], offset: [0.06531369, 0.04726785, 0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-2144, -12385, -3010, 30110], [0, 0, -10215, 31134], [0, 0, -5697, 32268], [81, 54, -5204, 32351], [0, 0, -11094, 30832], [0, 0, -5665, 32274], [94, 140, -6409, 32134], [0, 0, -11958, 30507], [0, 0, -5969, 32219], [-227, -232, -4139, 32503], [0, 0, -10658, 30985], [0, 0, -5608, 32284], [-519, -573, -3153, 32606], [0, 0, -10025, 31196], [0, 0, -5313, 32333]] },
    // 441 wrap base right
    HandFit { centre: [0.0000500, 0.0000000, 0.1301775], offset: [0.06525015, 0.04717730, -0.00000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-2141, -12396, -3019, 30105], [0, 0, -10196, 31140], [0, 0, -5708, 32266], [81, 54, -5210, 32350], [0, 0, -11095, 30831], [0, 0, -5667, 32273], [94, 141, -6426, 32130], [0, 0, -11968, 30503], [0, 0, -5975, 32218], [-226, -231, -4146, 32502], [0, 0, -10662, 30984], [0, 0, -5613, 32283], [-522, -576, -3112, 32610], [0, 0, -10019, 31198], [0, 0, -5316, 32333]] },
    // 442 wrap base left
    HandFit { centre: [0.0005000, 0.0013000, 0.1118425], offset: [0.07949140, 0.04258992, -0.01532091], axes: [1, -2, 3], mirror: 1,
        joints: [[-2952, -12552, -3751, 29889], [0, 0, -9196, 31450], [0, 0, -5927, 32226], [-38, -16, -6846, 32044], [0, 0, -13208, 29987], [0, 0, -6436, 32129], [4, -179, -7015, 32007], [0, 0, -13906, 29670], [0, 0, -6831, 32047], [-12, -40, -3620, 32566], [0, 0, -12245, 30393], [0, 0, -6157, 32183], [-259, -237, -2049, 32701], [0, 0, -10803, 30935], [0, 0, -5501, 32302]] },
    // 442 wrap base right
    HandFit { centre: [0.0005000, 0.0013000, 0.1118425], offset: [0.07917766, 0.04077710, -0.01512549], axes: [1, -2, 3], mirror: 1,
        joints: [[-2824, -12478, -3947, 29907], [0, 0, -9152, 31463], [0, 0, -5923, 32227], [-41, -11, -6730, 32068], [0, 0, -13145, 30015], [0, 0, -6412, 32134], [0, -184, -6878, 32036], [0, 0, -13779, 29729], [0, 0, -6810, 32051], [-20, -45, -3530, 32576], [0, 0, -12222, 30402], [0, 0, -6130, 32188], [-273, -255, -1926, 32708], [0, 0, -10736, 30958], [0, 0, -5476, 32306]] },
    // 444 tray base left
    HandFit { centre: [0.0000000, 0.0000000, -0.0010000], offset: [0.02585794, 0.04900573, -0.00585328], axes: [2, -3, 1], mirror: 1,
        joints: [[-8260, -8808, 10147, 28721], [0, 0, -373, 32765], [0, 0, -1147, 32747], [27, -609, -2241, 32685], [0, 0, -5329, 32331], [0, 0, -2586, 32665], [64, 105, -3371, 32593], [0, 0, -5885, 32234], [0, 0, -2782, 32649], [-6, 331, -2460, 32673], [0, 0, -5462, 32309], [0, 0, -2671, 32658], [-17, 952, -1961, 32694], [0, 0, -5243, 32345], [0, 0, -2620, 32662]] },
    // 444 tray base right
    HandFit { centre: [0.0000000, 0.0000000, -0.0010000], offset: [0.02595067, 0.05012315, -0.00615522], axes: [2, -3, 1], mirror: 1,
        joints: [[-8134, -7872, 9799, 29146], [0, 0, -130, 32767], [0, 0, -1147, 32747], [-35, -609, -2421, 32672], [0, 0, -4710, 32427], [0, 0, -2114, 32699], [-260, 137, -3118, 32617], [0, 0, -5982, 32216], [0, 0, -2972, 32632], [-8, 326, -2495, 32670], [0, 0, -5424, 32315], [0, 0, -2656, 32659], [-18, 952, -1981, 32693], [0, 0, -5235, 32346], [0, 0, -2618, 32662]] },
    // 445 tray base left
    HandFit { centre: [-0.0002500, 0.0000000, 0.0049000], offset: [0.03140729, 0.04959036, -0.00640456], axes: [2, -3, 1], mirror: 1,
        joints: [[-8601, -8632, 10235, 28643], [0, 0, -1738, 32721], [0, 0, -1686, 32724], [92, -1049, -2095, 32683], [0, 0, -5312, 32334], [0, 0, -2656, 32659], [57, 95, -3222, 32608], [0, 0, -5964, 32220], [0, 0, -2886, 32640], [-116, 295, -2498, 32670], [0, 0, -5318, 32333], [0, 0, -2503, 32671], [-10, 992, -2429, 32662], [0, 0, -5590, 32287], [0, 0, -2786, 32648]] },
    // 445 tray base right
    HandFit { centre: [-0.0002500, 0.0000000, 0.0049000], offset: [0.03181493, 0.04960864, -0.00640388], axes: [2, -3, 1], mirror: 1,
        joints: [[-8076, -8345, 9939, 28983], [0, 0, 3, 32767], [0, 0, -1691, 32723], [140, -583, -2230, 32686], [0, 0, -5140, 32361], [0, 0, -2377, 32681], [-103, 85, -3165, 32613], [0, 0, -6141, 32186], [0, 0, -3022, 32627], [-1, 318, -2531, 32668], [0, 0, -5407, 32318], [0, 0, -2548, 32668], [-9, 992, -2421, 32662], [0, 0, -5608, 32284], [0, 0, -2793, 32648]] },
    // 446 tray base left
    HandFit { centre: [-0.0000015, -0.0000019, 0.0039998], offset: [0.02624713, 0.02179852, -0.00569956], axes: [2, -3, 1], mirror: 1,
        joints: [[777, 524, 8580, 31610], [0, 0, 55, 32767], [0, 0, -1004, 32752], [513, -348, -1840, 32709], [0, 0, -4843, 32407], [0, 0, -2797, 32647], [2417, -407, -3016, 32536], [0, 0, -5484, 32305], [0, 0, -2312, 32685], [-54, 356, -1871, 32712], [0, 0, -5376, 32323], [0, 0, -2863, 32642], [-18, 970, -1954, 32694], [0, 0, -5152, 32359], [0, 0, -2591, 32664]] },
    // 446 tray base right
    HandFit { centre: [-0.0000015, -0.0000019, 0.0039998], offset: [0.02606254, 0.02345967, -0.00582942], axes: [2, -3, 1], mirror: 1,
        joints: [[411, 605, 8777, 31561], [0, 0, -254, 32766], [0, 0, -1809, 32717], [34, -552, -1385, 32733], [0, 0, -4457, 32462], [0, 0, -2080, 32701], [252, 432, -2637, 32657], [0, 0, -5626, 32280], [0, 0, -2790, 32648], [-55, 320, -2158, 32694], [0, 0, -5167, 32357], [0, 0, -2554, 32667], [-20, 970, -2010, 32691], [0, 0, -5228, 32347], [0, 0, -2623, 32662]] },
    // 447 pack base left
    HandFit { centre: [-0.0595369, -0.0000500, -0.0752500], offset: [0.02859959, 0.03516664, -0.02859118], axes: [2, 1, 3], mirror: 1,
        joints: [[12713, -3386, 1901, 29950], [0, 0, -10073, 31180], [0, 0, -11167, 30805], [-18, -1, -610, 32761], [0, 0, -6524, 32111], [0, 0, -3621, 32566], [112, -27, -502, 32763], [0, 0, -6503, 32115], [0, 0, -3653, 32563], [141, -148, -115, 32766], [0, 0, -6397, 32137], [0, 0, -3657, 32562], [-61, -78, -919, 32754], [0, 0, -6867, 32039], [0, 0, -3888, 32535]] },
    // 447 pack base right
    HandFit { centre: [-0.0595369, -0.0000500, -0.0752500], offset: [0.02934000, 0.03418568, -0.02612608], axes: [2, 1, 3], mirror: 1,
        joints: [[11962, -4519, 694, 30161], [0, 0, -10428, 31063], [0, 0, -14867, 29200], [-15, -13, -1008, 32751], [0, 0, -6684, 32078], [0, 0, -3658, 32562], [114, -39, -609, 32761], [0, 0, -6583, 32099], [0, 0, -3658, 32562], [143, -144, -127, 32766], [0, 0, -6410, 32134], [0, 0, -3654, 32563], [-53, -68, -1335, 32740], [0, 0, -7059, 31998], [0, 0, -3965, 32526]] },
    // 448 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0069000], offset: [0.02018519, 0.03797584, -0.01188133], axes: [2, -3, 1], mirror: 1,
        joints: [[2395, -5902, 4579, 31814], [0, 0, -2190, 32694], [0, 0, -1438, 32735], [289, -297, -5760, 32254], [0, 0, -7494, 31899], [0, 0, -3520, 32577], [89, 128, -5506, 32301], [0, 0, -7237, 31958], [0, 0, -3351, 32595], [-313, 383, -4034, 32514], [0, 0, -6016, 32210], [0, 0, -3037, 32626], [-73, 883, -2981, 32619], [0, 0, -5893, 32233], [0, 0, -2874, 32641]] },
    // 448 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0069000], offset: [0.02046682, 0.03835247, -0.01096123], axes: [2, -3, 1], mirror: 1,
        joints: [[2393, -5939, 4515, 31817], [0, 0, -2190, 32694], [0, 0, -1438, 32735], [292, -292, -5679, 32269], [0, 0, -7455, 31908], [0, 0, -3509, 32579], [90, 130, -5482, 32305], [0, 0, -7254, 31954], [0, 0, -3356, 32595], [-405, 521, -3997, 32516], [0, 0, -6316, 32152], [0, 0, -3043, 32625], [-72, 883, -2952, 32622], [0, 0, -5919, 32228], [0, 0, -2883, 32640]] },
    // 449 tray base left
    HandFit { centre: [-0.0117000, 0.0049500, -0.0201000], offset: [0.02716744, 0.02503722, -0.01115360], axes: [2, -3, 1], mirror: 1,
        joints: [[2133, -3065, 6045, 31987], [0, 0, -1952, 32709], [0, 0, -1456, 32735], [-911, -793, -2112, 32677], [0, 0, -4540, 32451], [0, 0, -1769, 32719], [52, 103, -3043, 32625], [0, 0, -5821, 32246], [0, 0, -2818, 32646], [4, 362, -3226, 32606], [0, 0, -5928, 32226], [0, 0, -2873, 32641], [-31, 960, -2499, 32657], [0, 0, -5585, 32287], [0, 0, -2781, 32649]] },
    // 449 tray base right
    HandFit { centre: [-0.0117000, 0.0049500, -0.0201000], offset: [0.02433429, 0.02389485, -0.01188190], axes: [2, -3, 1], mirror: 1,
        joints: [[713, -3054, 7059, 31844], [0, 0, -2008, 32705], [0, 0, -1456, 32735], [43, -564, -1848, 32710], [0, 0, -5170, 32357], [0, 0, -2537, 32669], [47, 93, -3003, 32629], [0, 0, -5779, 32253], [0, 0, -2790, 32648], [-4, 333, -2454, 32673], [0, 0, -5527, 32298], [0, 0, -2729, 32653], [-23, 960, -2239, 32676], [0, 0, -5464, 32308], [0, 0, -2733, 32653]] },
    // 451 tray base left
    HandFit { centre: [0.0000000, -0.0008000, -0.0183000], offset: [0.02452417, 0.02995615, -0.01543746], axes: [2, -3, 1], mirror: 1,
        joints: [[-1009, -4484, 10554, 30678], [0, 0, -1727, 32721], [0, 0, -1464, 32734], [-477, -1857, -4319, 32424], [0, 0, -6194, 32176], [0, 0, -2285, 32687], [253, 49, -4639, 32436], [0, 0, -6871, 32039], [0, 0, -3241, 32606], [-163, 954, -3217, 32594], [0, 0, -5852, 32240], [0, 0, -2842, 32644], [-48, 927, -2764, 32637], [0, 0, -5864, 32238], [0, 0, -2903, 32638]] },
    // 451 tray base right
    HandFit { centre: [0.0000000, -0.0008000, -0.0183000], offset: [0.02806013, 0.03102625, -0.01393378], axes: [2, -3, 1], mirror: 1,
        joints: [[2455, -3272, 6236, 31907], [0, 0, -2105, 32699], [0, 0, -1464, 32734], [66, -656, -4779, 32410], [0, 0, -6790, 32056], [0, 0, -3209, 32610], [101, 170, -4919, 32395], [0, 0, -6844, 32044], [0, 0, -3200, 32610], [-39, 445, -3635, 32562], [0, 0, -6266, 32162], [0, 0, -3019, 32628], [-49, 927, -2815, 32633], [0, 0, -5877, 32236], [0, 0, -2908, 32638]] },
    // 452 tray base left
    HandFit { centre: [0.0000000, -0.0240000, 0.0058000], offset: [0.03206428, 0.04377826, -0.02309969], axes: [2, -3, 1], mirror: 1,
        joints: [[-4546, -4186, 10389, 30456], [0, 0, 223, 32766], [0, 0, -323, 32765], [111, -600, -1695, 32717], [0, 0, -4906, 32398], [0, 0, -2374, 32681], [72, 27, -2088, 32700], [0, 0, -5358, 32326], [0, 0, -2702, 32655], [-56, 331, -2429, 32675], [0, 0, -5308, 32334], [0, 0, -2552, 32667], [-15, 987, -2247, 32675], [0, 0, -5412, 32317], [0, 0, -2708, 32655]] },
    // 452 tray base right
    HandFit { centre: [0.0000000, -0.0240000, 0.0058000], offset: [0.03286110, 0.04309935, -0.02190888], axes: [2, -3, 1], mirror: 1,
        joints: [[-4464, -4585, 9388, 30734], [0, 0, -32, 32767], [0, 0, -404, 32765], [26, -608, -1728, 32716], [0, 0, -5026, 32379], [0, 0, -2475, 32673], [147, 36, -2219, 32691], [0, 0, -5422, 32315], [0, 0, -2736, 32653], [-169, 315, -2468, 32672], [0, 0, -5543, 32295], [0, 0, -2784, 32649], [-17, 987, -2326, 32669], [0, 0, -5447, 32311], [0, 0, -2722, 32654]] },
    // 453 tray base left
    HandFit { centre: [0.0011000, -0.0026000, 0.0080000], offset: [0.02275438, 0.02634755, 0.00108623], axes: [2, -3, 1], mirror: 1,
        joints: [[-533, 2033, 8198, 31655], [0, 0, -2339, 32683], [0, 0, -1397, 32737], [-13, -635, -1753, 32714], [0, 0, -5387, 32321], [0, 0, -2591, 32664], [-142, -160, -2529, 32669], [0, 0, -5896, 32232], [0, 0, -2869, 32641], [-251, -207, -1523, 32730], [0, 0, -5492, 32304], [0, 0, -2970, 32632], [-97, 753, -1810, 32708], [0, 0, -5438, 32313], [0, 0, -2692, 32656]] },
    // 453 tray base right
    HandFit { centre: [0.0011000, -0.0026000, 0.0080000], offset: [0.02259315, 0.02629421, 0.00167898], axes: [2, -3, 1], mirror: 1,
        joints: [[-651, 1922, 8159, 31670], [0, 0, -1634, 32726], [0, 0, -1528, 32731], [-250, -1091, -1597, 32709], [0, 0, -5556, 32293], [0, 0, -2793, 32648], [-139, -294, -2582, 32663], [0, 0, -5699, 32268], [0, 0, -2820, 32645], [-118, -420, -1204, 32742], [0, 0, -6050, 32204], [0, 0, -3125, 32618], [-5, 968, -1880, 32699], [0, 0, -5366, 32325], [0, 0, -2514, 32670]] },
    // 454 tray base left
    HandFit { centre: [0.0000000, 0.0006000, 0.0049000], offset: [0.01798126, 0.02069303, 0.00560684], axes: [2, -3, 1], mirror: 1,
        joints: [[-1070, 6119, 12863, 29489], [0, 0, -4927, 32395], [0, 0, -1612, 32727], [-526, 3122, -2418, 32524], [0, 0, -2860, 32642], [0, 0, -2633, 32661], [48, 96, -1768, 32719], [0, 0, -4951, 32391], [0, 0, -2651, 32660], [-32, 209, -1863, 32713], [0, 0, -5185, 32354], [0, 0, -2771, 32650], [-43, 959, -2781, 32635], [0, 0, -5652, 32276], [0, 0, -2821, 32645]] },
    // 454 tray base right
    HandFit { centre: [0.0000000, 0.0006000, 0.0049000], offset: [0.02178138, 0.02615237, -0.00543964], axes: [2, -3, 1], mirror: 1,
        joints: [[-2153, -808, 8962, 31434], [0, 0, -2488, 32672], [0, 0, -1612, 32727], [97, -518, -1806, 32713], [0, 0, -5156, 32359], [0, 0, -2576, 32666], [52, 109, -2320, 32685], [0, 0, -5422, 32315], [0, 0, -2683, 32657], [-7, 334, -2276, 32686], [0, 0, -5417, 32316], [0, 0, -2679, 32657], [-20, 960, -1988, 32693], [0, 0, -5306, 32335], [0, 0, -2661, 32659]] },
    // 456 tray base left
    HandFit { centre: [0.0085500, 0.0010000, -0.0143000], offset: [0.02973913, 0.02644318, -0.00376502], axes: [2, -3, 1], mirror: 1,
        joints: [[784, 774, 8881, 31521], [0, 0, -2165, 32695], [0, 0, -1488, 32733], [40, -637, -3399, 32584], [0, 0, -5962, 32220], [0, 0, -2820, 32645], [60, 107, -4754, 32420], [0, 0, -6611, 32093], [0, 0, -3071, 32623], [38, 346, -3326, 32596], [0, 0, -5494, 32303], [0, 0, -2719, 32654], [-34, 941, -2408, 32665], [0, 0, -5503, 32302], [0, 0, -2734, 32653]] },
    // 456 tray base right
    HandFit { centre: [0.0085500, 0.0010000, -0.0143000], offset: [0.02996254, 0.02688796, -0.00177728], axes: [2, -3, 1], mirror: 1,
        joints: [[-442, 382, 8608, 31611], [0, 0, -4624, 32439], [0, 0, -1431, 32736], [162, -607, -4128, 32500], [0, 0, -4427, 32467], [0, 0, -2668, 32658], [197, 26, -5394, 32319], [0, 0, -4883, 32401], [0, 0, -2963, 32633], [-297, 455, -3732, 32549], [0, 0, -4825, 32410], [0, 0, -1671, 32724], [84, 905, -2538, 32656], [0, 0, -5913, 32229], [0, 0, -2591, 32664]] },
    // 458 tray base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0054000], offset: [0.02500117, 0.04204319, -0.00900325], axes: [2, -3, 1], mirror: 1,
        joints: [[3598, -4440, 3948, 32022], [0, 0, -3050, 32625], [0, 0, -1579, 32729], [318, -184, -6348, 32144], [0, 0, -6995, 32012], [0, 0, -3108, 32619], [96, 239, -5446, 32310], [0, 0, -6708, 32073], [0, 0, -3010, 32628], [10, 370, -3897, 32532], [0, 0, -6055, 32203], [0, 0, -2850, 32643], [-56, 884, -2976, 32620], [0, 0, -5686, 32270], [0, 0, -2771, 32650]] },
    // 458 tray base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0054000], offset: [0.02540477, 0.04209531, -0.00896454], axes: [2, -3, 1], mirror: 1,
        joints: [[3591, -4434, 3970, 32021], [0, 0, -3050, 32625], [0, 0, -1579, 32729], [352, -139, -6291, 32155], [0, 0, -7134, 31981], [0, 0, -3174, 32613], [96, 241, -5494, 32302], [0, 0, -6764, 32061], [0, 0, -3032, 32626], [5, 364, -3853, 32538], [0, 0, -6062, 32201], [0, 0, -2856, 32642], [-56, 884, -2957, 32621], [0, 0, -5689, 32269], [0, 0, -2773, 32649]] },
    // 611 wrap base left
    HandFit { centre: [0.0000000, 0.0001500, 0.0326100], offset: [0.06290166, 0.03405140, -0.01991809], axes: [1, -2, 3], mirror: 1,
        joints: [[-4278, -13883, -3745, 29131], [0, 0, -9184, 31454], [0, 0, -5990, 32215], [-5, 48, -7802, 31825], [0, 0, -12808, 30160], [0, 0, -6411, 32134], [121, 83, -9033, 31497], [0, 0, -13599, 29812], [0, 0, -6780, 32058], [92, 135, -7948, 31788], [0, 0, -12787, 30169], [0, 0, -6457, 32124], [-422, -336, -6335, 32144], [0, 0, -11958, 30507], [0, 0, -6106, 32193]] },
    // 611 wrap base right
    HandFit { centre: [0.0000000, 0.0001500, 0.0326100], offset: [0.06338270, 0.03402224, -0.01944064], axes: [1, -2, 3], mirror: 1,
        joints: [[-4410, -13813, -3624, 29160], [0, 0, -9277, 31426], [0, 0, -5990, 32215], [1, 36, -7830, 31818], [0, 0, -12803, 30162], [0, 0, -6396, 32137], [121, 85, -9065, 31488], [0, 0, -13587, 29817], [0, 0, -6772, 32060], [107, 137, -7917, 31796], [0, 0, -12749, 30185], [0, 0, -6453, 32125], [-442, -355, -6330, 32145], [0, 0, -11938, 30515], [0, 0, -6104, 32193]] },
    // 618 bar base left
    HandFit { centre: [-0.0007500, 0.0007500, 0.0500000], offset: [0.03430211, 0.01535871, 0.01953848], axes: [1, -2, 3], mirror: 1,
        joints: [[7319, -11016, -2351, 29887], [0, 0, -15265, 28994], [0, 0, -15557, 28838], [-842, -172, -15799, 28694], [0, 0, -21474, 24749], [0, 0, -11418, 30713], [-471, 120, -15024, 29116], [0, 0, -22111, 24182], [0, 0, -11732, 30595], [-783, 1805, -15532, 28785], [0, 0, -19466, 26358], [0, 0, -11071, 30840], [-2567, -3572, -16156, 28166], [0, 0, -6871, 32039], [0, 0, -8903, 31534]] },
    // 618 bar base right
    HandFit { centre: [-0.0007500, 0.0007500, 0.0500000], offset: [0.02779274, 0.02032024, 0.00327810], axes: [1, -2, 3], mirror: 1,
        joints: [[10339, -11851, -7524, 27744], [0, 0, -15564, 28835], [0, 0, -15495, 28872], [-963, -4, -13126, 30007], [0, 0, -23438, 22898], [0, 0, -12647, 30228], [-951, -95, -12692, 30194], [0, 0, -23699, 22628], [0, 0, -12892, 30124], [-968, -294, -11004, 30847], [0, 0, -23254, 23085], [0, 0, -12738, 30190], [2030, -687, -9888, 31166], [0, 0, -24015, 22292], [0, 0, -13360, 29920]] },
    // 619 bar base left
    HandFit { centre: [-0.0007500, 0.0007500, 0.0500000], offset: [0.02176211, 0.02756271, 0.00244115], axes: [1, -2, 3], mirror: 1,
        joints: [[11665, -9416, -8137, 27977], [0, 0, -14965, 29150], [0, 0, -15751, 28733], [-935, 21, -13135, 30005], [0, 0, -23254, 23086], [0, 0, -12499, 30289], [-885, -126, -13518, 29835], [0, 0, -23390, 22948], [0, 0, -12592, 30251], [-737, -289, -12093, 30443], [0, 0, -22798, 23536], [0, 0, -12427, 30319], [926, -216, -12718, 30183], [0, 0, -24409, 21861], [0, 0, -13718, 29757]] },
    // 619 bar base right
    HandFit { centre: [-0.0007500, 0.0007500, 0.0500000], offset: [0.03537880, 0.04232975, 0.02820687], axes: [1, -2, 3], mirror: 1,
        joints: [[10471, -9631, -5417, 29016], [0, 0, -10734, 30959], [0, 0, -14746, 29261], [-778, 721, -12858, 30120], [0, 0, -17156, 27917], [0, 0, -10529, 31029], [-307, -270, -14854, 29204], [0, 0, -16717, 28182], [0, 0, -12361, 30346], [-3661, -5379, -4736, 31763], [0, 0, -17776, 27526], [0, 0, -11382, 30727], [1385, -2827, -4855, 32252], [0, 0, -23314, 23025], [0, 0, -12032, 30478]] },
    // 620 bar base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0500000], offset: [0.03707256, 0.03869911, 0.01874304], axes: [1, -2, 3], mirror: 1,
        joints: [[10415, -9898, -6306, 28766], [0, 0, -10418, 31067], [0, 0, -13075, 30045], [-316, 164, -11946, 30510], [0, 0, -18690, 26914], [0, 0, -10586, 31010], [173, -127, -12107, 30447], [0, 0, -19428, 26386], [0, 0, -10972, 30875], [22, -1369, -9648, 31284], [0, 0, -19074, 26643], [0, 0, -10558, 31020], [1234, 2156, -870, 32661], [0, 0, -19251, 26515], [0, 0, -12749, 30185]] },
    // 620 bar base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0500000], offset: [0.02723803, 0.02296211, 0.00460589], axes: [1, -2, 3], mirror: 1,
        joints: [[10591, -11187, -8227, 27725], [0, 0, -14822, 29223], [0, 0, -16018, 28585], [-124, 117, -12594, 30250], [0, 0, -23520, 22814], [0, 0, -12546, 30270], [96, -213, -12968, 30091], [0, 0, -23309, 23029], [0, 0, -12015, 30485], [292, 130, -11038, 30850], [0, 0, -22964, 23373], [0, 0, -12434, 30316], [-172, -1299, -7149, 31951], [0, 0, -23321, 23017], [0, 0, -13081, 30043]] },
    // 621 wrap base left
    HandFit { centre: [0.0000000, 0.0001500, 0.0517650], offset: [0.05896995, 0.03868558, 0.00132656], axes: [1, -2, 3], mirror: 1,
        joints: [[-2324, -11657, -5457, 30043], [0, 0, -7471, 31904], [0, 0, -5396, 32320], [202, -62, -8697, 31591], [0, 0, -12798, 30164], [0, 0, -6338, 32148], [-409, -311, -9357, 31398], [0, 0, -13294, 29949], [0, 0, -6602, 32095], [-5, 2, -8631, 31610], [0, 0, -13201, 29990], [0, 0, -6610, 32093], [74, 57, -8804, 31562], [0, 0, -13399, 29902], [0, 0, -6737, 32067]] },
    // 621 wrap base right
    HandFit { centre: [0.0000000, 0.0001500, 0.0517650], offset: [0.06011594, 0.03914666, 0.00311743], axes: [1, -2, 3], mirror: 1,
        joints: [[-2321, -11595, -5507, 30058], [0, 0, -6987, 32013], [0, 0, -5239, 32345], [35, 15, -8630, 31610], [0, 0, -13106, 30032], [0, 0, -6451, 32126], [52, -109, -9085, 31482], [0, 0, -13665, 29782], [0, 0, -6748, 32065], [21, 106, -8382, 31677], [0, 0, -13259, 29964], [0, 0, -6641, 32087], [68, 48, -8680, 31596], [0, 0, -13413, 29896], [0, 0, -6748, 32065]] },
    // 624 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0178075], offset: [0.05797344, 0.03050934, -0.00772028], axes: [1, -2, 3], mirror: 1,
        joints: [[-2752, -14159, -5299, 28940], [0, 0, -6036, 32206], [0, 0, -5235, 32346], [58, 43, -8340, 31688], [0, 0, -13016, 30071], [0, 0, -6387, 32138], [-131, -86, -8853, 31548], [0, 0, -13284, 29954], [0, 0, -6553, 32105], [-159, -111, -8789, 31566], [0, 0, -13050, 30056], [0, 0, -6477, 32121], [-126, -176, -11501, 30681], [0, 0, -14274, 29494], [0, 0, -7039, 32002]] },
    // 624 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0178075], offset: [0.05780768, 0.03060054, -0.00765538], axes: [1, -2, 3], mirror: 1,
        joints: [[-2571, -14210, -5399, 28914], [0, 0, -5716, 32264], [0, 0, -5209, 32350], [46, 37, -8335, 31689], [0, 0, -12997, 30079], [0, 0, -6382, 32139], [-129, -85, -8843, 31551], [0, 0, -13269, 29960], [0, 0, -6551, 32105], [-164, -116, -8782, 31568], [0, 0, -13039, 30061], [0, 0, -6473, 32121], [-125, -175, -11483, 30688], [0, 0, -14274, 29494], [0, 0, -7036, 32003]] },
    // x060_food_0_6 pinch base left
    HandFit { centre: [0.0005914, 0.0006659, 0.0053215], offset: [0.04810022, 0.05199119, 0.02893176], axes: [3, 2, 1], mirror: 1,
        joints: [[5683, -5456, -2833, 31679], [0, 0, -4892, 32400], [0, 0, -3769, 32549], [406, 475, -7280, 31942], [0, 0, -14030, 29612], [0, 0, -7897, 31801], [267, 43, -9270, 31427], [0, 0, -14595, 29337], [0, 0, -7646, 31862], [158, 103, -11808, 30565], [0, 0, -16014, 28587], [0, 0, -8359, 31683], [-162, -46, -12650, 30226], [0, 0, -16185, 28491], [0, 0, -8442, 31661]] },
    // x060_food_0_6 pinch base right
    HandFit { centre: [0.0005914, 0.0006659, 0.0053215], offset: [0.04458143, 0.04845939, 0.03308915], axes: [3, 2, 1], mirror: 1,
        joints: [[5870, -3050, 101, 32092], [0, 0, -4275, 32487], [0, 0, -3693, 32558], [-1024, 1040, -11316, 30716], [0, 0, -10546, 31024], [0, 0, -8981, 31512], [207, -22, -9431, 31380], [0, 0, -14975, 29145], [0, 0, -8132, 31742], [158, 104, -11926, 30519], [0, 0, -16038, 28574], [0, 0, -8368, 31680], [-162, -46, -12714, 30199], [0, 0, -16195, 28485], [0, 0, -8446, 31660]] },
    // x060_seal_0_1 pinch base left
    HandFit { centre: [-0.0283742, 0.0000000, 0.0065426], offset: [0.05376343, 0.05700883, 0.01581837], axes: [3, 2, 1], mirror: 1,
        joints: [[4714, -4387, -3505, 31936], [0, 0, -3867, 32538], [0, 0, -2943, 32635], [-371, -71, -6448, 32124], [0, 0, -13727, 29753], [0, 0, -6922, 32028], [-99, 69, -14878, 29195], [0, 0, -20220, 25784], [0, 0, -10028, 31195], [194, 74, -14031, 29610], [0, 0, -18164, 27271], [0, 0, -9362, 31401], [-164, -55, -13627, 29799], [0, 0, -17335, 27806], [0, 0, -9015, 31503]] },
    // x060_seal_0_1 pinch base right
    HandFit { centre: [-0.0283742, 0.0000000, 0.0065426], offset: [0.05357332, 0.06063224, 0.01306211], axes: [3, 2, 1], mirror: 1,
        joints: [[4790, -4014, -3599, 31963], [0, 0, -3956, 32527], [0, 0, -2956, 32633], [746, 154, -6771, 32051], [0, 0, -12558, 30265], [0, 0, -5269, 32341], [-66, 87, -14913, 29176], [0, 0, -20236, 25772], [0, 0, -10033, 31193], [162, 57, -14021, 29615], [0, 0, -18150, 27281], [0, 0, -9356, 31403], [-164, -55, -13623, 29800], [0, 0, -17328, 27810], [0, 0, -9011, 31503]] },
    // x062_food_0_6 pinch base left
    HandFit { centre: [0.0001406, -0.0000525, -0.0875146], offset: [0.04492678, 0.05256560, 0.02663373], axes: [2, 1, 3], mirror: 0,
        joints: [[4672, -4691, -3446, 31906], [0, 0, -3806, 32545], [0, 0, -2804, 32647], [-73, -73, -8159, 31735], [0, 0, -13832, 29704], [0, 0, -7086, 31992], [-144, -27, -9153, 31462], [0, 0, -13473, 29869], [0, 0, -7194, 31968], [464, 307, -11802, 30563], [0, 0, -15474, 28883], [0, 0, -8096, 31751], [299, 187, -12385, 30334], [0, 0, -16188, 28489], [0, 0, -8500, 31645]] },
    // x062_food_0_6 pinch base right
    HandFit { centre: [0.0001406, -0.0000525, -0.0875146], offset: [0.04451971, 0.05244773, 0.02807211], axes: [2, 1, 3], mirror: 0,
        joints: [[4544, -5086, -3299, 31879], [0, 0, -3678, 32560], [0, 0, -2807, 32647], [87, 87, -8406, 31670], [0, 0, -13798, 29720], [0, 0, -7079, 31993], [-188, -72, -9043, 31494], [0, 0, -13086, 30041], [0, 0, -7014, 32008], [465, 307, -11778, 30572], [0, 0, -15314, 28968], [0, 0, -8018, 31771], [299, 187, -12382, 30336], [0, 0, -16103, 28537], [0, 0, -8458, 31657]] },
    // x062_seal_0_1 pinch base left
    HandFit { centre: [-0.0477268, -0.0000000, 0.0067392], offset: [0.04991601, 0.05577838, 0.03183545], axes: [3, 2, 1], mirror: 1,
        joints: [[4853, -3813, -4141, 31913], [0, 0, -4217, 32494], [0, 0, -2807, 32647], [109, 73, -7576, 31879], [0, 0, -14663, 29303], [0, 0, -7514, 31894], [1109, 640, -13313, 29913], [0, 0, -18472, 27064], [0, 0, -9285, 31424], [647, 436, -12800, 30154], [0, 0, -16751, 28162], [0, 0, -8687, 31595], [68, 89, -12615, 30241], [0, 0, -16519, 28298], [0, 0, -8644, 31606]] },
    // x062_seal_0_1 pinch base right
    HandFit { centre: [-0.0477268, -0.0000000, 0.0067392], offset: [0.05020592, 0.05606800, 0.03227122], axes: [3, 2, 1], mirror: 1,
        joints: [[4846, -3824, -4107, 31917], [0, 0, -4175, 32500], [0, 0, -2793, 32648], [132, 99, -7507, 31895], [0, 0, -14688, 29290], [0, 0, -7450, 31909], [1116, 633, -13308, 29915], [0, 0, -18467, 27067], [0, 0, -9283, 31424], [647, 436, -12798, 30154], [0, 0, -16751, 28162], [0, 0, -8687, 31595], [68, 89, -12614, 30241], [0, 0, -16519, 28298], [0, 0, -8644, 31606]] },
    // x063_lid_0_3 pinch base left
    HandFit { centre: [-0.0009826, 0.0000123, 0.2979516], offset: [0.04687316, 0.05594026, 0.02292247], axes: [1, -2, 3], mirror: 1,
        joints: [[4490, -2901, -4021, 32077], [0, 0, -4328, 32480], [0, 0, -3335, 32597], [214, 138, -8237, 31714], [0, 0, -14969, 29148], [0, 0, -7611, 31871], [615, 206, -11653, 30618], [0, 0, -16198, 28483], [0, 0, -8368, 31681], [252, 167, -12344, 30351], [0, 0, -16416, 28358], [0, 0, -8568, 31627], [-188, -46, -12803, 30161], [0, 0, -16428, 28352], [0, 0, -8580, 31624]] },
    // x063_lid_0_3 pinch base right
    HandFit { centre: [-0.0009826, 0.0000123, 0.2979516], offset: [0.04687318, 0.05594077, 0.02292229], axes: [1, -2, 3], mirror: 1,
        joints: [[4490, -2901, -4021, 32077], [0, 0, -4328, 32480], [0, 0, -3335, 32597], [214, 138, -8237, 31714], [0, 0, -14969, 29148], [0, 0, -7611, 31871], [615, 206, -11653, 30618], [0, 0, -16198, 28483], [0, 0, -8368, 31681], [252, 167, -12344, 30351], [0, 0, -16416, 28358], [0, 0, -8568, 31627], [-188, -46, -12803, 30161], [0, 0, -16428, 28352], [0, 0, -8580, 31624]] },
    // x064_lid_0_7 pinch base left
    HandFit { centre: [0.0000233, 0.0004851, 0.2887262], offset: [0.04720481, 0.05312639, 0.02492204], axes: [3, 2, 1], mirror: 1,
        joints: [[5075, -3498, -3152, 32027], [0, 0, -3708, 32557], [0, 0, -2822, 32645], [26, 20, -8083, 31754], [0, 0, -14303, 29481], [0, 0, -7361, 31929], [696, 354, -11343, 30731], [0, 0, -15746, 28736], [0, 0, -8164, 31734], [451, 276, -12578, 30252], [0, 0, -16497, 28311], [0, 0, -8602, 31618], [-80, -6, -12858, 30139], [0, 0, -16552, 28279], [0, 0, -8705, 31590]] },
    // x064_lid_0_7 pinch base right
    HandFit { centre: [0.0000233, 0.0004851, 0.2887262], offset: [0.04719561, 0.05306737, 0.02493080], axes: [3, 2, 1], mirror: 1,
        joints: [[5125, -3469, -3241, 32014], [0, 0, -3824, 32543], [0, 0, -2902, 32638], [32, 24, -8080, 31755], [0, 0, -14293, 29485], [0, 0, -7356, 31931], [684, 346, -11346, 30730], [0, 0, -15745, 28736], [0, 0, -8164, 31734], [451, 276, -12579, 30252], [0, 0, -16497, 28311], [0, 0, -8602, 31618], [-80, -6, -12859, 30138], [0, 0, -16552, 28279], [0, 0, -8705, 31590]] },
    // x065_lid_0_1 pinch base left
    HandFit { centre: [0.0000000, 0.0000000, 0.2492624], offset: [0.04622007, 0.05551707, 0.02279517], axes: [1, -2, 3], mirror: 1,
        joints: [[4931, -3446, -4296, 31922], [0, 0, -4357, 32476], [0, 0, -2909, 32638], [153, 127, -8402, 31671], [0, 0, -14350, 29458], [0, 0, -7304, 31943], [605, 280, -13942, 29645], [0, 0, -16863, 28095], [0, 0, -8538, 31635], [257, 155, -13210, 29985], [0, 0, -16758, 28158], [0, 0, -8718, 31586], [-313, -113, -13358, 29919], [0, 0, -16730, 28174], [0, 0, -8757, 31575]] },
    // x065_lid_0_1 pinch base right
    HandFit { centre: [0.0000000, 0.0000000, 0.2492624], offset: [0.04620310, 0.05550077, 0.02274037], axes: [1, -2, 3], mirror: 1,
        joints: [[4990, -3530, -4306, 31903], [0, 0, -4376, 32473], [0, 0, -2983, 32631], [153, 128, -8434, 31662], [0, 0, -14335, 29465], [0, 0, -7311, 31941], [619, 290, -13974, 29630], [0, 0, -16882, 28083], [0, 0, -8548, 31632], [257, 155, -13223, 29979], [0, 0, -16765, 28153], [0, 0, -8721, 31585], [-313, -113, -13363, 29916], [0, 0, -16733, 28172], [0, 0, -8758, 31575]] },
    // x066_lid_0_3 pinch base left
    HandFit { centre: [0.0004494, 0.0000000, 0.2694551], offset: [0.04792950, 0.05450140, 0.02158880], axes: [-2, 3, 1], mirror: 0,
        joints: [[5090, -3139, -4519, 31898], [0, 0, -4477, 32460], [0, 0, -2946, 32634], [83, 3, -7936, 31791], [0, 0, -14494, 29387], [0, 0, -7391, 31923], [632, 318, -13210, 29978], [0, 0, -17086, 27960], [0, 0, -8722, 31585], [208, 150, -12655, 30223], [0, 0, -16583, 28261], [0, 0, -8646, 31606], [-273, -92, -12995, 30079], [0, 0, -16554, 28278], [0, 0, -8638, 31608]] },
    // x067_lid_0_3 pinch base left
    HandFit { centre: [0.0000000, 0.0000000, 0.3027586], offset: [0.05131983, 0.05506707, 0.02261291], axes: [1, -2, 3], mirror: 1,
        joints: [[4841, -3866, -4293, 31888], [0, 0, -4320, 32481], [0, 0, -2983, 32631], [88, 297, -8203, 31722], [0, 0, -15235, 29010], [0, 0, -7791, 31827], [645, 174, -13258, 29957], [0, 0, -17888, 27454], [0, 0, -9013, 31503], [157, 59, -12837, 30148], [0, 0, -17153, 27919], [0, 0, -8905, 31534], [-361, -136, -13285, 29951], [0, 0, -16858, 28098], [0, 0, -8771, 31571]] },
    // x067_lid_0_3 pinch base right
    HandFit { centre: [0.0000000, 0.0000000, 0.3027586], offset: [0.05137984, 0.05501207, 0.02250968], axes: [1, -2, 3], mirror: 1,
        joints: [[4837, -3783, -4253, 31904], [0, 0, -4358, 32476], [0, 0, -2999, 32629], [88, 297, -8189, 31726], [0, 0, -15242, 29006], [0, 0, -7796, 31826], [627, 220, -13235, 29968], [0, 0, -17912, 27438], [0, 0, -9029, 31498], [151, 57, -12800, 30163], [0, 0, -17158, 27915], [0, 0, -8909, 31533], [-361, -136, -13264, 29960], [0, 0, -16862, 28095], [0, 0, -8774, 31571]] },
    // x068_lid_0_3 pinch base left
    HandFit { centre: [-0.0010201, 0.0000000, 0.2984937], offset: [0.05052703, 0.05567165, 0.02266596], axes: [1, -2, 3], mirror: 1,
        joints: [[4617, -3780, -4241, 31939], [0, 0, -4389, 32472], [0, 0, -3160, 32614], [246, 164, -8188, 31726], [0, 0, -15040, 29111], [0, 0, -7626, 31867], [514, 329, -12901, 30114], [0, 0, -18309, 27174], [0, 0, -9372, 31398], [284, 113, -13152, 30010], [0, 0, -17345, 27799], [0, 0, -9028, 31499], [-329, -112, -13305, 29942], [0, 0, -16902, 28071], [0, 0, -8810, 31560]] },
    // x068_lid_0_3 pinch base right
    HandFit { centre: [-0.0010201, 0.0000000, 0.2984937], offset: [0.05052750, 0.05567408, 0.02266535], axes: [1, -2, 3], mirror: 1,
        joints: [[4617, -3780, -4241, 31939], [0, 0, -4389, 32472], [0, 0, -3159, 32614], [246, 164, -8188, 31726], [0, 0, -15039, 29112], [0, 0, -7626, 31867], [514, 329, -12901, 30114], [0, 0, -18308, 27175], [0, 0, -9371, 31399], [284, 113, -13152, 30010], [0, 0, -17346, 27799], [0, 0, -9028, 31499], [-329, -112, -13305, 29942], [0, 0, -16902, 28071], [0, 0, -8810, 31560]] },
    // x070_lid_0_1 pinch base left
    HandFit { centre: [0.0000000, 0.0000000, 0.2098439], offset: [0.04730810, 0.04926440, 0.02714140], axes: [3, 2, 1], mirror: 1,
        joints: [[4920, -3592, -660, 32189], [0, 0, -2209, 32692], [0, 0, -2459, 32675], [153, 130, -5466, 32307], [0, 0, -12595, 30250], [0, 0, -6576, 32100], [328, 244, -8403, 31669], [0, 0, -13720, 29756], [0, 0, -7237, 31958], [563, 266, -11748, 30582], [0, 0, -15899, 28651], [0, 0, -8300, 31698], [267, 172, -12252, 30389], [0, 0, -16445, 28342], [0, 0, -8637, 31608]] },
    // x071_lid_0_1 pinch base left
    HandFit { centre: [0.0000000, -0.0000108, 0.0192664], offset: [0.04682840, 0.05271240, 0.02057920], axes: [-2, 3, 1], mirror: 0,
        joints: [[5089, -3066, -4816, 31862], [0, 0, -4813, 32412], [0, 0, -3167, 32614], [65, 19, -8233, 31716], [0, 0, -15189, 29034], [0, 0, -7668, 31857], [315, 61, -11045, 30848], [0, 0, -16204, 28480], [0, 0, -8276, 31705], [93, 62, -12390, 30334], [0, 0, -16567, 28270], [0, 0, -8617, 31614], [-291, -107, -13071, 30045], [0, 0, -16608, 28246], [0, 0, -8651, 31604]] },
    // x078_lid_0_1 pinch base left
    HandFit { centre: [0.0000000, -0.0001409, 0.2049647], offset: [0.04600375, 0.05080811, 0.02160680], axes: [3, 2, 1], mirror: 1,
        joints: [[4819, -3721, -3810, 31970], [0, 0, -4049, 32516], [0, 0, -2963, 32633], [3, 2, -8181, 31729], [0, 0, -14263, 29500], [0, 0, -7306, 31942], [40, 171, -9746, 31284], [0, 0, -14676, 29296], [0, 0, -7750, 31837], [59, 45, -12216, 30405], [0, 0, -16308, 28421], [0, 0, -8521, 31640], [-112, -35, -13164, 30006], [0, 0, -16973, 28029], [0, 0, -8878, 31541]] },
    // x078_lid_0_1 pinch base right
    HandFit { centre: [0.0000000, -0.0001409, 0.2049647], offset: [0.04615609, 0.05131235, 0.02099621], axes: [3, 2, 1], mirror: 1,
        joints: [[4815, -3716, -3927, 31957], [0, 0, -4106, 32509], [0, 0, -2907, 32638], [4, 3, -8071, 31757], [0, 0, -14167, 29546], [0, 0, -7286, 31947], [38, 334, -9695, 31298], [0, 0, -14407, 29430], [0, 0, -7751, 31837], [59, 45, -12216, 30405], [0, 0, -16308, 28421], [0, 0, -8521, 31640], [-112, -35, -13164, 30006], [0, 0, -16973, 28029], [0, 0, -8878, 31541]] },
    // x088_sushi_0_1536 pinch base left
    HandFit { centre: [0.0343005, -0.0225001, 0.0199398], offset: [0.04650490, 0.05036406, 0.02368626], axes: [3, 2, 1], mirror: 1,
        joints: [[5032, -3295, -3088, 32062], [0, 0, -3563, 32573], [0, 0, -2695, 32656], [53, 35, -7691, 31852], [0, 0, -13876, 29684], [0, 0, -7103, 31988], [205, 52, -9814, 31262], [0, 0, -14564, 29353], [0, 0, -7608, 31872], [112, 84, -12066, 30464], [0, 0, -16089, 28545], [0, 0, -8400, 31672], [-103, -23, -12930, 30108], [0, 0, -16684, 28201], [0, 0, -8726, 31584]] },
    // x088_sushi_0_1536 pinch base right
    HandFit { centre: [0.0343005, -0.0225001, 0.0199398], offset: [0.04650490, 0.05036444, 0.02368612], axes: [3, 2, 1], mirror: 1,
        joints: [[5032, -3295, -3088, 32062], [0, 0, -3563, 32573], [0, 0, -2695, 32656], [53, 35, -7691, 31851], [0, 0, -13876, 29684], [0, 0, -7103, 31988], [205, 52, -9814, 31262], [0, 0, -14564, 29353], [0, 0, -7608, 31872], [112, 84, -12066, 30464], [0, 0, -16089, 28545], [0, 0, -8400, 31672], [-103, -23, -12930, 30108], [0, 0, -16684, 28201], [0, 0, -8726, 31584]] },
    // x088_sushi_0_24 pinch base left
    HandFit { centre: [-0.0450004, 0.0225001, 0.0199398], offset: [0.04650500, 0.05034466, 0.02394764], axes: [3, 2, 1], mirror: 1,
        joints: [[5033, -3305, -3032, 32066], [0, 0, -3573, 32572], [0, 0, -2717, 32654], [50, 32, -7714, 31846], [0, 0, -13858, 29692], [0, 0, -7113, 31986], [266, 64, -9906, 31233], [0, 0, -14589, 29340], [0, 0, -7622, 31868], [142, 102, -12053, 30469], [0, 0, -16078, 28551], [0, 0, -8396, 31673], [-89, -14, -12870, 30134], [0, 0, -16670, 28210], [0, 0, -8721, 31585]] },
    // x088_sushi_0_24 pinch base right
    HandFit { centre: [-0.0450004, 0.0225001, 0.0199398], offset: [0.04650500, 0.05034505, 0.02394737], axes: [3, 2, 1], mirror: 1,
        joints: [[5033, -3305, -3032, 32066], [0, 0, -3573, 32572], [0, 0, -2717, 32654], [50, 32, -7715, 31846], [0, 0, -13858, 29692], [0, 0, -7113, 31986], [266, 64, -9906, 31233], [0, 0, -14589, 29340], [0, 0, -7622, 31868], [142, 102, -12053, 30469], [0, 0, -16078, 28551], [0, 0, -8396, 31673], [-89, -14, -12870, 30134], [0, 0, -16670, 28210], [0, 0, -8721, 31585]] },
    // x088_sushi_0_384 pinch base left
    HandFit { centre: [-0.0053494, 0.0225001, 0.0199398], offset: [0.04671290, 0.04988161, 0.01933046], axes: [3, 2, 1], mirror: 1,
        joints: [[5097, -3154, -3645, 32007], [0, 0, -3999, 32522], [0, 0, -2788, 32648], [16, 11, -7730, 31842], [0, 0, -13972, 29639], [0, 0, -7149, 31978], [70, 58, -9337, 31408], [0, 0, -14368, 29449], [0, 0, -7517, 31893], [93, 63, -11986, 30496], [0, 0, -16042, 28571], [0, 0, -8374, 31679], [-129, -37, -12861, 30137], [0, 0, -16612, 28244], [0, 0, -8688, 31594]] },
    // x088_sushi_0_384 pinch base right
    HandFit { centre: [-0.0053494, 0.0225001, 0.0199398], offset: [0.04671290, 0.04988191, 0.01933024], axes: [3, 2, 1], mirror: 1,
        joints: [[5097, -3154, -3644, 32007], [0, 0, -3999, 32522], [0, 0, -2788, 32648], [16, 11, -7730, 31842], [0, 0, -13972, 29639], [0, 0, -7150, 31978], [70, 58, -9337, 31408], [0, 0, -14368, 29449], [0, 0, -7517, 31893], [93, 63, -11986, 30496], [0, 0, -16042, 28571], [0, 0, -8374, 31679], [-129, -37, -12861, 30137], [0, 0, -16612, 28244], [0, 0, -8688, 31594]] },
    // x088_sushi_0_6 pinch base left
    HandFit { centre: [-0.0450004, -0.0225001, 0.0199398], offset: [0.04670470, 0.04981419, 0.01898389], axes: [3, 2, 1], mirror: 1,
        joints: [[5117, -3114, -3699, 32002], [0, 0, -4011, 32521], [0, 0, -2780, 32649], [16, 11, -7753, 31837], [0, 0, -13979, 29636], [0, 0, -7151, 31977], [76, 62, -9321, 31413], [0, 0, -14350, 29458], [0, 0, -7509, 31895], [102, 67, -11979, 30499], [0, 0, -16034, 28576], [0, 0, -8370, 31680], [-120, -33, -12849, 30142], [0, 0, -16604, 28249], [0, 0, -8684, 31595]] },
    // x088_sushi_0_6 pinch base right
    HandFit { centre: [-0.0450004, -0.0225001, 0.0199398], offset: [0.04670470, 0.04981446, 0.01898371], axes: [3, 2, 1], mirror: 1,
        joints: [[5117, -3114, -3699, 32002], [0, 0, -4011, 32521], [0, 0, -2780, 32649], [16, 11, -7753, 31837], [0, 0, -13979, 29635], [0, 0, -7151, 31977], [76, 62, -9321, 31413], [0, 0, -14350, 29458], [0, 0, -7509, 31895], [102, 67, -11979, 30499], [0, 0, -16034, 28576], [0, 0, -8370, 31680], [-120, -33, -12849, 30142], [0, 0, -16604, 28249], [0, 0, -8684, 31595]] },
    // x088_sushi_0_6144 pinch base left
    HandFit { centre: [0.0343005, 0.0225001, 0.0199398], offset: [0.04674880, 0.05048180, 0.02384470], axes: [3, 2, 1], mirror: 1,
        joints: [[4971, -3476, -2993, 32061], [0, 0, -3615, 32567], [0, 0, -2732, 32653], [54, 36, -7624, 31868], [0, 0, -13874, 29685], [0, 0, -7113, 31986], [224, 43, -9781, 31272], [0, 0, -14610, 29330], [0, 0, -7664, 31858], [115, 85, -12052, 30470], [0, 0, -16078, 28551], [0, 0, -8399, 31672], [-162, -37, -12838, 30147], [0, 0, -16566, 28271], [0, 0, -8667, 31600]] },
    // x088_sushi_0_96 pinch base left
    HandFit { centre: [-0.0053494, -0.0225001, 0.0199398], offset: [0.04642810, 0.05039070, 0.02303700], axes: [3, 2, 1], mirror: 1,
        joints: [[4995, -3448, -3109, 32050], [0, 0, -3655, 32563], [0, 0, -2675, 32658], [45, 28, -7678, 31855], [0, 0, -13824, 29708], [0, 0, -7081, 31993], [186, 55, -9777, 31274], [0, 0, -14447, 29410], [0, 0, -7535, 31889], [127, 88, -12131, 30438], [0, 0, -16058, 28562], [0, 0, -8382, 31677], [-167, -50, -12885, 30127], [0, 0, -16574, 28266], [0, 0, -8693, 31593]] },
    // x089_sushi_0_112 pinch base left
    HandFit { centre: [-0.0470796, 0.0237409, 0.0180879], offset: [0.04599079, 0.05420667, 0.03144477], axes: [-2, 3, 1], mirror: 0,
        joints: [[4798, -4504, -2510, 32001], [0, 0, -3466, 32583], [0, 0, -2823, 32645], [56, 61, -7548, 31886], [0, 0, -14033, 29610], [0, 0, -7161, 31975], [929, 391, -11613, 30623], [0, 0, -15802, 28705], [0, 0, -8148, 31738], [439, 355, -12002, 30485], [0, 0, -16156, 28507], [0, 0, -8456, 31657], [113, 104, -12447, 30311], [0, 0, -16442, 28343], [0, 0, -8621, 31613]] },
    // x089_sushi_0_112 pinch base right
    HandFit { centre: [-0.0470796, 0.0237409, 0.0180879], offset: [0.04600730, 0.05408900, 0.03146120], axes: [-2, 3, 1], mirror: 0,
        joints: [[4820, -4509, -2522, 31996], [0, 0, -3445, 32585], [0, 0, -2774, 32649], [55, 60, -7491, 31899], [0, 0, -13989, 29631], [0, 0, -7153, 31977], [929, 391, -11613, 30623], [0, 0, -15802, 28705], [0, 0, -8148, 31738], [439, 355, -12002, 30485], [0, 0, -16156, 28507], [0, 0, -8456, 31657], [113, 104, -12447, 30311], [0, 0, -16442, 28343], [0, 0, -8621, 31613]] },
    // x089_sushi_0_14 pinch base left
    HandFit { centre: [-0.0470363, -0.0237557, 0.0180874], offset: [0.05535324, 0.05654649, 0.02627522], axes: [-2, 3, 1], mirror: 0,
        joints: [[4824, -3850, -2543, 32080], [0, 0, -3323, 32598], [0, 0, -2381, 32680], [256, 265, -6463, 32121], [0, 0, -14574, 29348], [0, 0, -7515, 31894], [1046, 549, -13060, 30029], [0, 0, -19363, 26434], [0, 0, -9756, 31281], [518, 304, -12465, 30298], [0, 0, -17486, 27711], [0, 0, -9090, 31481], [-68, 14, -12618, 30240], [0, 0, -16912, 28065], [0, 0, -8836, 31553]] },
    // x089_sushi_0_14 pinch base right
    HandFit { centre: [-0.0470363, -0.0237557, 0.0180874], offset: [0.05574648, 0.05666369, 0.02635003], axes: [-2, 3, 1], mirror: 0,
        joints: [[4813, -3863, -2556, 32079], [0, 0, -3283, 32602], [0, 0, -2220, 32692], [249, 260, -6468, 32120], [0, 0, -14596, 29336], [0, 0, -7526, 31891], [1021, 531, -13007, 30053], [0, 0, -19315, 26469], [0, 0, -9750, 31283], [518, 304, -12465, 30298], [0, 0, -17486, 27711], [0, 0, -9090, 31481], [-68, 14, -12618, 30240], [0, 0, -16912, 28065], [0, 0, -8836, 31553]] },
    // x089_sushi_0_458752 pinch base left
    HandFit { centre: [0.0256213, 0.0237409, 0.0180824], offset: [0.05492870, 0.05464340, 0.02624540], axes: [-2, 3, 1], mirror: 0,
        joints: [[4810, -3597, -2454, 32118], [0, 0, -3121, 32618], [0, 0, -2334, 32684], [103, 79, -6352, 32145], [0, 0, -15062, 29100], [0, 0, -7816, 31821], [962, 533, -13167, 29985], [0, 0, -19764, 26136], [0, 0, -9967, 31214], [496, 290, -12654, 30219], [0, 0, -17686, 27584], [0, 0, -9178, 31455], [-94, 2, -12786, 30169], [0, 0, -17081, 27963], [0, 0, -8912, 31532]] },
    // x089_sushi_0_458752 pinch base right
    HandFit { centre: [0.0256213, 0.0237409, 0.0180824], offset: [0.05493941, 0.05511956, 0.02635429], axes: [-2, 3, 1], mirror: 0,
        joints: [[4800, -3610, -2342, 32127], [0, 0, -3124, 32618], [0, 0, -2415, 32678], [-6, 241, -6435, 32128], [0, 0, -14980, 29142], [0, 0, -7849, 31813], [978, 545, -13247, 29949], [0, 0, -19815, 26096], [0, 0, -9984, 31209], [496, 290, -12672, 30212], [0, 0, -17697, 27577], [0, 0, -9183, 31454], [-94, 2, -12794, 30166], [0, 0, -17085, 27960], [0, 0, -8914, 31531]] },
    // x089_sushi_0_57344 pinch base left
    HandFit { centre: [0.0255885, -0.0237540, 0.0180483], offset: [0.05134512, 0.05643157, 0.03036907], axes: [-2, 3, 1], mirror: 0,
        joints: [[4982, -3868, -2323, 32070], [0, 0, -3143, 32616], [0, 0, -2505, 32671], [216, 158, -6365, 32142], [0, 0, -14509, 29379], [0, 0, -7369, 31928], [904, 450, -13435, 29869], [0, 0, -18835, 26813], [0, 0, -9460, 31372], [538, 300, -12924, 30104], [0, 0, -17196, 27892], [0, 0, -8918, 31530], [-88, 13, -12859, 30138], [0, 0, -16773, 28149], [0, 0, -8758, 31575]] },
    // x089_sushi_0_57344 pinch base right
    HandFit { centre: [0.0255885, -0.0237540, 0.0180483], offset: [0.05130474, 0.05669511, 0.03024206], axes: [-2, 3, 1], mirror: 0,
        joints: [[4934, -3947, -2203, 32076], [0, 0, -3018, 32628], [0, 0, -2463, 32674], [210, 153, -6451, 32125], [0, 0, -14577, 29346], [0, 0, -7386, 31924], [903, 449, -13427, 29873], [0, 0, -18834, 26813], [0, 0, -9460, 31372], [540, 301, -12936, 30099], [0, 0, -17201, 27889], [0, 0, -8920, 31530], [-88, 13, -12864, 30136], [0, 0, -16775, 28148], [0, 0, -8759, 31575]] },
    // x089_sushi_0_7168 pinch base left
    HandFit { centre: [-0.0108485, 0.0237671, 0.0180495], offset: [0.05202740, 0.05727914, 0.03043698], axes: [-2, 3, 1], mirror: 0,
        joints: [[4722, -4463, -2827, 31992], [0, 0, -3451, 32585], [0, 0, -2539, 32669], [-4, 277, -6282, 32158], [0, 0, -14460, 29404], [0, 0, -7394, 31922], [721, 693, -13333, 29915], [0, 0, -18303, 27179], [0, 0, -9170, 31458], [589, 207, -12748, 30179], [0, 0, -17528, 27684], [0, 0, -9118, 31473], [-13, 43, -12719, 30198], [0, 0, -16969, 28031], [0, 0, -8866, 31545]] },
    // x089_sushi_0_7168 pinch base right
    HandFit { centre: [-0.0108485, 0.0237671, 0.0180495], offset: [0.05197730, 0.05722030, 0.03032040], axes: [-2, 3, 1], mirror: 0,
        joints: [[4657, -4600, -2705, 31992], [0, 0, -3309, 32599], [0, 0, -2488, 32672], [67, 118, -6237, 32168], [0, 0, -14502, 29383], [0, 0, -7449, 31909], [721, 693, -13320, 29921], [0, 0, -18281, 27193], [0, 0, -9160, 31461], [589, 207, -12744, 30181], [0, 0, -17521, 27689], [0, 0, -9115, 31474], [-13, 43, -12717, 30199], [0, 0, -16966, 28033], [0, 0, -8865, 31545]] },
    // x089_sushi_0_896 pinch base left
    HandFit { centre: [-0.0107116, -0.0237565, 0.0180827], offset: [0.05198034, 0.05643223, 0.02972331], axes: [-2, 3, 1], mirror: 0,
        joints: [[5049, -3661, -2306, 32085], [0, 0, -3028, 32627], [0, 0, -2391, 32680], [183, -43, -6164, 32181], [0, 0, -14915, 29176], [0, 0, -7690, 31852], [1039, 622, -13141, 29992], [0, 0, -18645, 26945], [0, 0, -9419, 31384], [593, 352, -12619, 30232], [0, 0, -16841, 28108], [0, 0, -8744, 31579], [-4, 55, -12594, 30250], [0, 0, -16573, 28267], [0, 0, -8666, 31600]] },
    // x089_sushi_0_896 pinch base right
    HandFit { centre: [-0.0107116, -0.0237565, 0.0180827], offset: [0.05219294, 0.05628180, 0.02982675], axes: [-2, 3, 1], mirror: 0,
        joints: [[4591, -3966, -2361, 32114], [0, 0, -3043, 32625], [0, 0, -2338, 32683], [176, -49, -6034, 32206], [0, 0, -14860, 29204], [0, 0, -7667, 31857], [1048, 642, -13206, 29963], [0, 0, -18654, 26939], [0, 0, -9415, 31385], [571, 339, -12492, 30285], [0, 0, -16789, 28139], [0, 0, -8728, 31583], [-4, 55, -12539, 30273], [0, 0, -16552, 28279], [0, 0, -8658, 31602]] },
    // x097_lid_0_3 palm base left
    HandFit { centre: [-0.0000185, -0.0000185, 0.0691146], offset: [0.02615888, 0.03884167, -0.00004421], axes: [2, -3, 1], mirror: 1,
        joints: [[3139, -673, -368, 32607], [0, 0, -6671, 32081], [0, 0, -1860, 32714], [187, -288, -2594, 32662], [0, 0, -5948, 32223], [0, 0, -2767, 32650], [55, 162, -2627, 32661], [0, 0, -5959, 32221], [0, 0, -2784, 32649], [-22, 240, -2186, 32693], [0, 0, -5584, 32288], [0, 0, -2662, 32659], [-65, 771, -1865, 32705], [0, 0, -5347, 32328], [0, 0, -2598, 32664]] },
    // x097_lid_0_3 palm base right
    HandFit { centre: [-0.0000185, -0.0000185, 0.0691146], offset: [0.02615255, 0.03881909, -0.00004207], axes: [2, -3, 1], mirror: 1,
        joints: [[3139, -668, -368, 32607], [0, 0, -6675, 32080], [0, 0, -1860, 32714], [187, -288, -2594, 32662], [0, 0, -5948, 32223], [0, 0, -2767, 32650], [55, 162, -2627, 32661], [0, 0, -5959, 32221], [0, 0, -2784, 32649], [-22, 240, -2186, 32693], [0, 0, -5584, 32288], [0, 0, -2662, 32659], [-65, 771, -1865, 32705], [0, 0, -5347, 32328], [0, 0, -2598, 32664]] },
    // x102_lid_0_3 pinch base left
    HandFit { centre: [0.0000001, 0.0000000, 0.2720586], offset: [0.04764430, 0.05676200, 0.02627660], axes: [-2, 3, 1], mirror: 0,
        joints: [[4070, -2659, -3184, 32248], [0, 0, -3640, 32564], [0, 0, -2355, 32682], [53, 37, -6976, 32016], [0, 0, -13959, 29645], [0, 0, -7151, 31977], [688, 256, -11104, 30820], [0, 0, -15768, 28723], [0, 0, -8169, 31732], [354, 237, -12280, 30376], [0, 0, -16417, 28358], [0, 0, -8571, 31626], [-143, -35, -12727, 30194], [0, 0, -16541, 28285], [0, 0, -8714, 31587]] },
    // x103_lid_0_3 pinch base left
    HandFit { centre: [-0.0000889, 0.0000000, 0.2455566], offset: [0.04749598, 0.04990851, 0.01805791], axes: [-2, 3, 1], mirror: 0,
        joints: [[5194, -2918, -4585, 31893], [0, 0, -4537, 32451], [0, 0, -2885, 32640], [4, 3, -8108, 31748], [0, 0, -14863, 29202], [0, 0, -7620, 31869], [68, 83, -9829, 31258], [0, 0, -15739, 28739], [0, 0, -8298, 31699], [68, 40, -12156, 30429], [0, 0, -16567, 28270], [0, 0, -8650, 31605], [-222, -85, -13034, 30062], [0, 0, -16698, 28193], [0, 0, -8706, 31589]] },
    // x103_lid_0_3 pinch base right
    HandFit { centre: [-0.0000889, 0.0000000, 0.2455566], offset: [0.04742950, 0.04997620, 0.01802120], axes: [-2, 3, 1], mirror: 0,
        joints: [[5188, -2929, -4561, 31896], [0, 0, -4521, 32454], [0, 0, -2884, 32640], [-1, 0, -8174, 31731], [0, 0, -14872, 29197], [0, 0, -7612, 31871], [68, 83, -9829, 31258], [0, 0, -15739, 28739], [0, 0, -8298, 31699], [68, 40, -12156, 30429], [0, 0, -16567, 28270], [0, 0, -8650, 31605], [-222, -85, -13034, 30062], [0, 0, -16698, 28193], [0, 0, -8706, 31589]] },
    // x104_lid_0_3 pinch base left
    HandFit { centre: [-0.0000941, 0.0000000, 0.3059559], offset: [0.04688436, 0.05217543, 0.01840241], axes: [-2, 3, 1], mirror: 0,
        joints: [[5195, -2779, -4297, 31945], [0, 0, -4859, 32405], [0, 0, -3177, 32613], [-19, -6, -7600, 31873], [0, 0, -14342, 29462], [0, 0, -7381, 31925], [92, 83, -9959, 31217], [0, 0, -14832, 29218], [0, 0, -7786, 31828], [85, 43, -12162, 30426], [0, 0, -16174, 28497], [0, 0, -8445, 31660], [-200, -73, -12974, 30088], [0, 0, -16512, 28302], [0, 0, -8619, 31613]] },
    // x104_lid_0_3 pinch base right
    HandFit { centre: [-0.0000941, 0.0000000, 0.3059559], offset: [0.04689740, 0.05222720, 0.01838270], axes: [-2, 3, 1], mirror: 0,
        joints: [[5193, -2783, -4284, 31947], [0, 0, -4849, 32406], [0, 0, -3175, 32613], [-20, -7, -7630, 31866], [0, 0, -14378, 29444], [0, 0, -7392, 31922], [92, 83, -9959, 31217], [0, 0, -14832, 29218], [0, 0, -7786, 31828], [85, 43, -12162, 30426], [0, 0, -16174, 28497], [0, 0, -8445, 31660], [-200, -73, -12974, 30088], [0, 0, -16512, 28302], [0, 0, -8619, 31613]] },
    // x105_lid_0_3 pinch base left
    HandFit { centre: [-0.0000944, 0.0000000, 0.3074365], offset: [0.04762781, 0.05010934, 0.01925991], axes: [-2, 3, 1], mirror: 0,
        joints: [[5148, -3046, -4257, 31934], [0, 0, -4378, 32473], [0, 0, -2895, 32639], [-11, -7, -7784, 31829], [0, 0, -14655, 29307], [0, 0, -7533, 31889], [160, 115, -9782, 31272], [0, 0, -15734, 28742], [0, 0, -8276, 31705], [116, 72, -12052, 30470], [0, 0, -16546, 28282], [0, 0, -8642, 31607], [-193, -64, -12894, 30123], [0, 0, -16697, 28194], [0, 0, -8718, 31586]] },
    // x105_lid_0_3 pinch base right
    HandFit { centre: [-0.0000944, 0.0000000, 0.3074365], offset: [0.04752310, 0.05022000, 0.01931420], axes: [-2, 3, 1], mirror: 0,
        joints: [[5147, -3048, -4250, 31935], [0, 0, -4373, 32474], [0, 0, -2894, 32639], [-7, -4, -7932, 31792], [0, 0, -14689, 29290], [0, 0, -7520, 31892], [160, 115, -9782, 31272], [0, 0, -15734, 28742], [0, 0, -8276, 31705], [116, 72, -12052, 30470], [0, 0, -16546, 28282], [0, 0, -8642, 31607], [-193, -64, -12894, 30123], [0, 0, -16697, 28194], [0, 0, -8718, 31586]] },
    // x107_lid_0_3 pinch base left
    HandFit { centre: [-0.0000850, 0.0000000, 0.2453873], offset: [0.04717061, 0.05075905, 0.01773053], axes: [-2, 3, 1], mirror: 0,
        joints: [[5438, -2435, -4537, 31900], [0, 0, -4715, 32426], [0, 0, -3342, 32596], [-10, -6, -8309, 31696], [0, 0, -14655, 29307], [0, 0, -7498, 31898], [74, 58, -10358, 31087], [0, 0, -15159, 29050], [0, 0, -7935, 31792], [50, 34, -12347, 30352], [0, 0, -16330, 28408], [0, 0, -8521, 31640], [-245, -97, -13134, 30019], [0, 0, -16607, 28247], [0, 0, -8662, 31601]] },
    // x107_lid_0_3 pinch base right
    HandFit { centre: [-0.0000850, 0.0000000, 0.2453873], offset: [0.04720470, 0.05081740, 0.01776960], axes: [-2, 3, 1], mirror: 0,
        joints: [[5441, -2426, -4548, 31898], [0, 0, -4724, 32425], [0, 0, -3344, 32596], [-6, -3, -8353, 31684], [0, 0, -14703, 29283], [0, 0, -7511, 31895], [74, 58, -10358, 31087], [0, 0, -15159, 29050], [0, 0, -7935, 31792], [50, 34, -12347, 30352], [0, 0, -16330, 28408], [0, 0, -8521, 31640], [-245, -97, -13134, 30019], [0, 0, -16607, 28247], [0, 0, -8662, 31601]] },
    // x108_lid_0_1 pinch base left
    HandFit { centre: [0.0000002, 0.0000005, 0.2883260], offset: [0.04681600, 0.05005733, 0.01849645], axes: [3, 2, 1], mirror: 1,
        joints: [[4649, -3559, -4654, 31902], [0, 0, -4493, 32458], [0, 0, -2813, 32646], [-6, -3, -8291, 31701], [0, 0, -14636, 29317], [0, 0, -7496, 31898], [97, 79, -10036, 31192], [0, 0, -15364, 28942], [0, 0, -8170, 31732], [71, 46, -12246, 30393], [0, 0, -16393, 28372], [0, 0, -8568, 31627], [-262, -103, -13089, 30038], [0, 0, -16641, 28227], [0, 0, -8689, 31594]] },
    // x108_lid_0_1 pinch base right
    HandFit { centre: [0.0000002, 0.0000005, 0.2883260], offset: [0.04684941, 0.05005074, 0.01846727], axes: [3, 2, 1], mirror: 1,
        joints: [[4651, -3558, -4665, 31900], [0, 0, -4500, 32457], [0, 0, -2814, 32646], [-5, -3, -8299, 31699], [0, 0, -14641, 29314], [0, 0, -7497, 31898], [88, 74, -10019, 31197], [0, 0, -15378, 28935], [0, 0, -8179, 31730], [71, 46, -12246, 30393], [0, 0, -16393, 28372], [0, 0, -8568, 31627], [-262, -103, -13089, 30038], [0, 0, -16641, 28227], [0, 0, -8689, 31594]] },
    // x109_lid_0_1 pinch base left
    HandFit { centre: [-0.0000005, 0.0000000, 0.2131729], offset: [0.04601558, 0.05212269, 0.02028948], axes: [-2, 3, 1], mirror: 0,
        joints: [[5375, -2725, -4644, 31871], [0, 0, -4724, 32425], [0, 0, -3088, 32621], [-7, -3, -8610, 31616], [0, 0, -14504, 29382], [0, 0, -7383, 31924], [239, 186, -11099, 30829], [0, 0, -15263, 28995], [0, 0, -7853, 31812], [72, 82, -12274, 30381], [0, 0, -16234, 28463], [0, 0, -8467, 31654], [-292, -95, -12921, 30110], [0, 0, -16579, 28263], [0, 0, -8663, 31601]] },
    // x109_lid_0_1 pinch base right
    HandFit { centre: [-0.0000005, 0.0000000, 0.2131729], offset: [0.04601190, 0.05212923, 0.02028481], axes: [-2, 3, 1], mirror: 0,
        joints: [[5375, -2731, -4648, 31870], [0, 0, -4730, 32424], [0, 0, -3091, 32621], [-6, -3, -8603, 31617], [0, 0, -14499, 29385], [0, 0, -7382, 31925], [237, 184, -11100, 30828], [0, 0, -15261, 28996], [0, 0, -7851, 31812], [72, 82, -12274, 30381], [0, 0, -16234, 28463], [0, 0, -8467, 31654], [-292, -95, -12921, 30110], [0, 0, -16579, 28263], [0, 0, -8663, 31601]] },
    // x110_nozzle_0_96 wrap base left
    HandFit { centre: [0.1070000, -0.0490000, 0.0930000], offset: [0.02922830, 0.03042095, 0.01894495], axes: [1, -2, 3], mirror: 1,
        joints: [[-127, -5815, -2954, 32111], [0, 0, -13615, 29804], [0, 0, -7533, 31889], [-172, -40, -11920, 30522], [0, 0, -20289, 25730], [0, 0, -10774, 30945], [289, 114, -12427, 30318], [0, 0, -20587, 25492], [0, 0, -10951, 30883], [-190, 237, -10601, 31003], [0, 0, -19719, 26169], [0, 0, -10620, 30998], [44, 0, -12211, 30407], [0, 0, -23227, 23112], [0, 0, -12570, 30260]] },
    // x110_nozzle_0_96 wrap base right
    HandFit { centre: [0.1070000, -0.0490000, 0.0930000], offset: [0.02897157, 0.03029687, 0.01946711], axes: [1, -2, 3], mirror: 1,
        joints: [[-113, -5804, -2971, 32112], [0, 0, -13628, 29799], [0, 0, -7533, 31889], [-134, -108, -11993, 30493], [0, 0, -20244, 25765], [0, 0, -10812, 30932], [275, 81, -12503, 30287], [0, 0, -20575, 25502], [0, 0, -10923, 30893], [-48, 311, -10668, 30980], [0, 0, -19723, 26166], [0, 0, -10674, 30980], [82, 21, -11999, 30491], [0, 0, -23077, 23262], [0, 0, -12457, 30307]] },
    // x111_lid_0_1 pinch base left
    HandFit { centre: [0.0000000, 0.0639995, 0.2499995], offset: [0.04587740, 0.05099159, 0.02538397], axes: [3, 2, 1], mirror: 0,
        joints: [[4558, -3927, -2689, 32098], [0, 0, -3313, 32599], [0, 0, -2865, 32642], [168, 98, -7252, 31954], [0, 0, -13425, 29890], [0, 0, -6770, 32060], [371, 108, -9867, 31244], [0, 0, -14531, 29369], [0, 0, -7564, 31882], [237, 147, -11994, 30492], [0, 0, -16007, 28591], [0, 0, -8355, 31684], [-76, 8, -12660, 30222], [0, 0, -16474, 28325], [0, 0, -8627, 31611]] },
    // x111_lid_0_1 pinch base right
    HandFit { centre: [0.0000000, 0.0639995, 0.2499995], offset: [0.04587740, 0.05099158, 0.02538398], axes: [3, 2, 1], mirror: 0,
        joints: [[4558, -3927, -2689, 32098], [0, 0, -3313, 32599], [0, 0, -2865, 32642], [168, 98, -7252, 31954], [0, 0, -13425, 29890], [0, 0, -6770, 32060], [371, 108, -9867, 31244], [0, 0, -14531, 29369], [0, 0, -7564, 31882], [237, 147, -11994, 30492], [0, 0, -16007, 28591], [0, 0, -8355, 31684], [-76, 8, -12660, 30222], [0, 0, -16474, 28325], [0, 0, -8627, 31611]] },
    // x115_lid_0_1 pinch base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1527833], offset: [0.04687647, 0.05176408, 0.01925712], axes: [-2, 3, 1], mirror: 0,
        joints: [[4751, -3928, -4681, 31840], [0, 0, -4297, 32484], [0, 0, -2149, 32696], [8, 5, -8043, 31764], [0, 0, -14337, 29464], [0, 0, -7340, 31934], [-37, 335, -10291, 31107], [0, 0, -14675, 29297], [0, 0, -7221, 31961], [109, 84, -12202, 30410], [0, 0, -16271, 28442], [0, 0, -8479, 31651], [-160, -50, -12990, 30082], [0, 0, -16689, 28198], [0, 0, -8720, 31585]] },
    // x115_lid_0_1 pinch base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1527833], offset: [0.04606999, 0.04987211, 0.01891837], axes: [-2, 3, 1], mirror: 0,
        joints: [[4762, -3722, -4519, 31886], [0, 0, -4247, 32491], [0, 0, -2623, 32662], [5, 3, -8354, 31684], [0, 0, -14584, 29342], [0, 0, -7405, 31919], [108, 460, -10456, 31050], [0, 0, -14974, 29145], [0, 0, -7450, 31909], [109, 84, -12202, 30410], [0, 0, -16271, 28442], [0, 0, -8479, 31651], [-160, -50, -12990, 30082], [0, 0, -16689, 28198], [0, 0, -8720, 31585]] },
    // x118_lid_0_1 pinch base left
    HandFit { centre: [0.0000000, -0.0000000, 0.0126499], offset: [0.04584683, 0.05123509, 0.01900286], axes: [-2, 3, 1], mirror: 0,
        joints: [[5123, -3040, -4835, 31856], [0, 0, -4744, 32422], [0, 0, -3062, 32624], [-5, -3, -8700, 31591], [0, 0, -14668, 29301], [0, 0, -7474, 31903], [73, 58, -10808, 30933], [0, 0, -15187, 29035], [0, 0, -7904, 31799], [-64, 2, -12332, 30358], [0, 0, -16197, 28484], [0, 0, -8453, 31658], [-298, -120, -13273, 29957], [0, 0, -16644, 28225], [0, 0, -8680, 31596]] },
    // x118_lid_0_1 pinch base right
    HandFit { centre: [0.0000000, -0.0000000, 0.0126499], offset: [0.04593153, 0.05119979, 0.01894210], axes: [-2, 3, 1], mirror: 0,
        joints: [[5124, -3041, -4839, 31855], [0, 0, -4747, 32421], [0, 0, -3063, 32624], [-4, -2, -8693, 31593], [0, 0, -14656, 29307], [0, 0, -7470, 31904], [58, 47, -10765, 30948], [0, 0, -15230, 29013], [0, 0, -7930, 31793], [-64, 2, -12332, 30358], [0, 0, -16197, 28484], [0, 0, -8453, 31658], [-298, -120, -13273, 29957], [0, 0, -16644, 28225], [0, 0, -8680, 31596]] },
    // x128_lid_0_3 pinch base left
    HandFit { centre: [-0.0641999, 0.0000000, -0.1433901], offset: [0.04794687, 0.05588514, 0.02376442], axes: [2, 1, 3], mirror: 0,
        joints: [[5663, -2698, -4008, 31910], [0, 0, -4580, 32445], [0, 0, -2991, 32630], [-32, -25, -7749, 31838], [0, 0, -14545, 29362], [0, 0, -7464, 31906], [734, 546, -11475, 30678], [0, 0, -16366, 28387], [0, 0, -8469, 31654], [400, 274, -11958, 30503], [0, 0, -16386, 28376], [0, 0, -8572, 31626], [14, 53, -12479, 30298], [0, 0, -16414, 28359], [0, 0, -8590, 31621]] },
    // x128_lid_0_3 pinch base right
    HandFit { centre: [-0.0641999, 0.0000000, -0.1433901], offset: [0.04768614, 0.05563103, 0.02337608], axes: [2, 1, 3], mirror: 0,
        joints: [[5362, -3160, -3558, 31973], [0, 0, -4195, 32497], [0, 0, -2856, 32642], [-31, -24, -7759, 31835], [0, 0, -14551, 29359], [0, 0, -7467, 31905], [734, 547, -11482, 30676], [0, 0, -16371, 28384], [0, 0, -8472, 31653], [400, 274, -11961, 30502], [0, 0, -16388, 28374], [0, 0, -8573, 31626], [14, 53, -12480, 30297], [0, 0, -16415, 28359], [0, 0, -8590, 31621]] },
    // x131_lid_0_3 pinch base left
    HandFit { centre: [0.0806052, -0.0159998, 0.0120001], offset: [0.04532448, 0.05096659, 0.01769552], axes: [-2, 3, 1], mirror: 0,
        joints: [[5151, -2814, -5560, 31754], [0, 0, -5120, 32364], [0, 0, -3021, 32627], [0, 1, -9281, 31425], [0, 0, -15140, 29060], [0, 0, -7694, 31851], [72, 71, -11240, 30779], [0, 0, -15730, 28744], [0, 0, -8197, 31725], [-31, -6, -12544, 30271], [0, 0, -16487, 28317], [0, 0, -8601, 31618], [-333, -134, -13241, 29970], [0, 0, -16610, 28245], [0, 0, -8654, 31604]] },
    // x131_lid_0_3 pinch base right
    HandFit { centre: [0.0806052, -0.0159998, 0.0120001], offset: [0.04527087, 0.05076212, 0.01767552], axes: [-2, 3, 1], mirror: 0,
        joints: [[5126, -2826, -5470, 31772], [0, 0, -5032, 32378], [0, 0, -3010, 32628], [-1, 0, -9138, 31467], [0, 0, -15028, 29117], [0, 0, -7665, 31858], [86, 82, -11208, 30790], [0, 0, -15711, 28755], [0, 0, -8188, 31728], [-31, -6, -12529, 30277], [0, 0, -16478, 28322], [0, 0, -8597, 31619], [-333, -134, -13232, 29974], [0, 0, -16605, 28248], [0, 0, -8652, 31604]] },
    // x133_lid_0_7 pinch base left
    HandFit { centre: [0.0373607, -0.0003669, -0.0459942], offset: [0.05687022, 0.04436349, 0.01907237], axes: [2, 1, 3], mirror: 0,
        joints: [[6753, -508, 423, 32057], [0, 0, -2753, 32651], [0, 0, -3405, 32590], [-50, 315, -4875, 32401], [0, 0, -10920, 30894], [0, 0, -5224, 32348], [687, -1072, -5466, 32283], [0, 0, -12099, 30451], [0, 0, -5922, 32227], [-1132, -1197, -4494, 32415], [0, 0, -10491, 31042], [0, 0, -5773, 32255], [224, 146, -8736, 31580], [0, 0, -14445, 29411], [0, 0, -7733, 31841]] },
    // x133_lid_0_7 pinch base right
    HandFit { centre: [0.0373607, -0.0003669, -0.0459942], offset: [0.05467685, 0.04347860, 0.01704512], axes: [2, 1, 3], mirror: 0,
        joints: [[5798, -230, 144, 32249], [0, 0, -2510, 32671], [0, 0, -2706, 32655], [-3, 0, -5508, 32301], [0, 0, -11998, 30491], [0, 0, -6226, 32170], [-97, -93, -6269, 32161], [0, 0, -12114, 30446], [0, 0, -6420, 32132], [-563, -432, -5004, 32375], [0, 0, -11964, 30505], [0, 0, -6518, 32112], [222, 149, -9162, 31459], [0, 0, -14535, 29367], [0, 0, -7767, 31833]] },
    // x134_lid_0_7 pinch base left
    HandFit { centre: [0.0373607, -0.0003669, -0.0459939], offset: [0.05659566, 0.04414446, 0.01813984], axes: [2, 1, 3], mirror: 0,
        joints: [[5657, -427, 313, 32271], [0, 0, -2830, 32645], [0, 0, -3336, 32597], [713, 1845, -5256, 32282], [0, 0, -11015, 30860], [0, 0, -5209, 32350], [-1157, -521, -5507, 32276], [0, 0, -11393, 30723], [0, 0, -6267, 32162], [-1229, -2070, -4960, 32300], [0, 0, -10613, 31001], [0, 0, -4291, 32485], [328, 233, -8288, 31699], [0, 0, -14071, 29592], [0, 0, -7503, 31897]] },
    // x134_lid_0_7 pinch base right
    HandFit { centre: [0.0373607, -0.0003669, -0.0459939], offset: [0.05385528, 0.04353519, 0.01610884], axes: [2, 1, 3], mirror: 0,
        joints: [[5657, -362, 281, 32272], [0, 0, -2818, 32646], [0, 0, -3316, 32599], [72, 55, -5421, 32315], [0, 0, -11996, 30492], [0, 0, -6232, 32169], [-100, -81, -6148, 32185], [0, 0, -12223, 30402], [0, 0, -6528, 32110], [-542, -425, -4958, 32382], [0, 0, -11838, 30554], [0, 0, -6429, 32130], [325, 237, -8656, 31601], [0, 0, -14180, 29540], [0, 0, -7550, 31885]] },
    // x136_food_0_1 palm part0 left
    HandFit { centre: [-0.0004213, -0.0049687, 0.0051324], offset: [0.01709582, 0.03723820, 0.01129157], axes: [2, -3, 1], mirror: 1,
        joints: [[1881, -408, -4168, 32444], [0, 0, -7963, 31785], [0, 0, -1947, 32709], [150, -394, -3228, 32605], [0, 0, -7405, 31919], [0, 0, -3381, 32592], [81, 193, -3251, 32605], [0, 0, -7369, 31928], [0, 0, -3386, 32592], [-173, -70, -2880, 32640], [0, 0, -6807, 32052], [0, 0, -3174, 32613], [-189, 506, -2736, 32648], [0, 0, -6462, 32123], [0, 0, -3049, 32625]] },
    // x136_food_0_1 palm part0 right
    HandFit { centre: [-0.0004213, -0.0049687, 0.0051324], offset: [0.01692984, 0.03714485, 0.01144036], axes: [2, -3, 1], mirror: 1,
        joints: [[1849, -474, -4217, 32438], [0, 0, -7952, 31787], [0, 0, -1947, 32709], [150, -394, -3229, 32605], [0, 0, -7405, 31919], [0, 0, -3381, 32592], [81, 193, -3251, 32605], [0, 0, -7369, 31928], [0, 0, -3386, 32592], [-173, -70, -2880, 32640], [0, 0, -6807, 32052], [0, 0, -3174, 32613], [-189, 506, -2736, 32648], [0, 0, -6462, 32123], [0, 0, -3049, 32625]] },
    // x136_food_0_1 palm part1 left
    HandFit { centre: [-0.0004213, -0.0049687, 0.0051324], offset: [0.01705394, 0.03738212, 0.01133875], axes: [2, -3, 1], mirror: 1,
        joints: [[1868, -439, -4179, 32443], [0, 0, -7966, 31784], [0, 0, -1947, 32709], [150, -394, -3229, 32605], [0, 0, -7405, 31919], [0, 0, -3381, 32592], [81, 193, -3251, 32605], [0, 0, -7369, 31928], [0, 0, -3386, 32592], [-173, -70, -2880, 32640], [0, 0, -6807, 32052], [0, 0, -3174, 32613], [-189, 506, -2736, 32648], [0, 0, -6462, 32123], [0, 0, -3049, 32625]] },
    // x136_food_0_1 palm part1 right
    HandFit { centre: [-0.0004213, -0.0049687, 0.0051324], offset: [0.01646737, 0.03038672, 0.01599284], axes: [2, -3, 1], mirror: 1,
        joints: [[1796, -212, -4970, 32337], [0, 0, -7896, 31801], [0, 0, -1947, 32709], [150, -394, -3234, 32604], [0, 0, -7405, 31919], [0, 0, -3381, 32592], [81, 193, -3251, 32605], [0, 0, -7369, 31928], [0, 0, -3386, 32592], [-173, -70, -2880, 32640], [0, 0, -6807, 32052], [0, 0, -3174, 32613], [-189, 506, -2736, 32648], [0, 0, -6462, 32123], [0, 0, -3049, 32625]] },
    // x136_food_0_1 palm part2 left
    HandFit { centre: [-0.0004213, -0.0049687, 0.0051324], offset: [0.01705394, 0.03738213, 0.01133875], axes: [2, -3, 1], mirror: 1,
        joints: [[1868, -439, -4179, 32443], [0, 0, -7966, 31784], [0, 0, -1947, 32709], [150, -394, -3229, 32605], [0, 0, -7405, 31919], [0, 0, -3381, 32592], [81, 193, -3251, 32605], [0, 0, -7369, 31928], [0, 0, -3386, 32592], [-173, -70, -2880, 32640], [0, 0, -6807, 32052], [0, 0, -3174, 32613], [-189, 506, -2736, 32648], [0, 0, -6462, 32123], [0, 0, -3049, 32625]] },
    // x136_food_0_1 palm part2 right
    HandFit { centre: [-0.0004213, -0.0049687, 0.0051324], offset: [0.01646728, 0.03038704, 0.01599271], axes: [2, -3, 1], mirror: 1,
        joints: [[1796, -212, -4971, 32337], [0, 0, -7896, 31801], [0, 0, -1947, 32709], [150, -394, -3233, 32604], [0, 0, -7405, 31919], [0, 0, -3381, 32592], [81, 193, -3251, 32605], [0, 0, -7369, 31928], [0, 0, -3386, 32592], [-173, -70, -2880, 32640], [0, 0, -6807, 32052], [0, 0, -3174, 32613], [-189, 506, -2736, 32648], [0, 0, -6462, 32123], [0, 0, -3049, 32625]] },
    // x137_food_0_1 palm part0 left
    HandFit { centre: [-0.0007341, -0.0049559, 0.0051314], offset: [0.02094577, 0.02817318, 0.00893515], axes: [2, -3, 1], mirror: 1,
        joints: [[3996, -1223, -2877, 32372], [0, 0, -8384, 31676], [0, 0, -1923, 32711], [132, -470, -5100, 32364], [0, 0, -8162, 31734], [0, 0, -3651, 32563], [89, 192, -5112, 32365], [0, 0, -8154, 31736], [0, 0, -3656, 32562], [-99, 74, -4466, 32461], [0, 0, -7522, 31892], [0, 0, -3431, 32587], [-222, 582, -4008, 32515], [0, 0, -7096, 31989], [0, 0, -3299, 32601]] },
    // x137_food_0_1 palm part0 right
    HandFit { centre: [-0.0007341, -0.0049559, 0.0051314], offset: [0.02328861, 0.02655247, 0.01052903], axes: [2, -3, 1], mirror: 1,
        joints: [[4499, -159, -3636, 32252], [0, 0, -8344, 31687], [0, 0, -1923, 32711], [132, -470, -5100, 32364], [0, 0, -8162, 31734], [0, 0, -3651, 32563], [89, 192, -5112, 32365], [0, 0, -8154, 31736], [0, 0, -3656, 32562], [-99, 74, -4466, 32461], [0, 0, -7522, 31892], [0, 0, -3431, 32587], [-222, 582, -4008, 32515], [0, 0, -7096, 31989], [0, 0, -3299, 32601]] },
    // x137_food_0_1 palm part1 left
    HandFit { centre: [-0.0007341, -0.0049559, 0.0051314], offset: [0.02018344, 0.02911955, 0.00945129], axes: [2, -3, 1], mirror: 1,
        joints: [[4235, -951, -3177, 32323], [0, 0, -8595, 31620], [0, 0, -1923, 32711], [132, -470, -5100, 32364], [0, 0, -8162, 31734], [0, 0, -3651, 32563], [89, 192, -5112, 32365], [0, 0, -8154, 31736], [0, 0, -3656, 32562], [-99, 74, -4466, 32461], [0, 0, -7522, 31892], [0, 0, -3431, 32587], [-222, 582, -4008, 32515], [0, 0, -7096, 31989], [0, 0, -3299, 32601]] },
    // x137_food_0_1 palm part1 right
    HandFit { centre: [-0.0007341, -0.0049559, 0.0051314], offset: [0.02073897, 0.02286430, 0.01425844], axes: [2, -3, 1], mirror: 1,
        joints: [[4133, -675, -4252, 32219], [0, 0, -8271, 31706], [0, 0, -1923, 32711], [132, -470, -5100, 32364], [0, 0, -8162, 31734], [0, 0, -3651, 32563], [89, 192, -5112, 32365], [0, 0, -8154, 31736], [0, 0, -3656, 32562], [-99, 74, -4466, 32461], [0, 0, -7522, 31892], [0, 0, -3431, 32587], [-222, 582, -4008, 32515], [0, 0, -7096, 31989], [0, 0, -3299, 32601]] },
    // x137_food_0_1 palm part2 left
    HandFit { centre: [-0.0007341, -0.0049559, 0.0051314], offset: [0.02018242, 0.02912023, 0.00945317], axes: [2, -3, 1], mirror: 1,
        joints: [[4235, -950, -3176, 32323], [0, 0, -8595, 31620], [0, 0, -1923, 32711], [132, -470, -5100, 32364], [0, 0, -8162, 31734], [0, 0, -3651, 32563], [89, 192, -5112, 32365], [0, 0, -8154, 31736], [0, 0, -3656, 32562], [-99, 74, -4466, 32461], [0, 0, -7522, 31892], [0, 0, -3431, 32587], [-222, 582, -4008, 32515], [0, 0, -7096, 31989], [0, 0, -3299, 32601]] },
    // x137_food_0_1 palm part2 right
    HandFit { centre: [-0.0007341, -0.0049559, 0.0051314], offset: [0.02073897, 0.02286433, 0.01425837], axes: [2, -3, 1], mirror: 1,
        joints: [[4133, -675, -4252, 32219], [0, 0, -8271, 31706], [0, 0, -1923, 32711], [132, -470, -5100, 32364], [0, 0, -8162, 31734], [0, 0, -3651, 32563], [89, 192, -5112, 32365], [0, 0, -8154, 31736], [0, 0, -3656, 32562], [-99, 74, -4466, 32461], [0, 0, -7522, 31892], [0, 0, -3431, 32587], [-222, 582, -4008, 32515], [0, 0, -7096, 31989], [0, 0, -3299, 32601]] },
    // x138_food_0_1 palm part0 left
    HandFit { centre: [-0.0011000, -0.0049793, 0.0051324], offset: [0.02026343, 0.02853454, 0.00846151], axes: [2, -3, 1], mirror: 1,
        joints: [[3955, -831, -3952, 32276], [0, 0, -7924, 31794], [0, 0, -2058, 32702], [128, -472, -4900, 32395], [0, 0, -8138, 31740], [0, 0, -3645, 32564], [123, 238, -4913, 32395], [0, 0, -8126, 31743], [0, 0, -3648, 32563], [-96, 77, -4265, 32488], [0, 0, -7490, 31899], [0, 0, -3422, 32588], [-196, 617, -3814, 32538], [0, 0, -7058, 31998], [0, 0, -3288, 32602]] },
    // x138_food_0_1 palm part0 right
    HandFit { centre: [-0.0011000, -0.0049793, 0.0051324], offset: [0.02311157, 0.02679103, 0.01000774], axes: [2, -3, 1], mirror: 1,
        joints: [[4452, 97, -4355, 32169], [0, 0, -7945, 31789], [0, 0, -2058, 32702], [128, -472, -4900, 32395], [0, 0, -8138, 31740], [0, 0, -3645, 32564], [123, 238, -4913, 32395], [0, 0, -8126, 31743], [0, 0, -3648, 32563], [-96, 77, -4265, 32488], [0, 0, -7490, 31899], [0, 0, -3422, 32588], [-196, 617, -3814, 32538], [0, 0, -7058, 31998], [0, 0, -3288, 32602]] },
    // x138_food_0_1 palm part1 left
    HandFit { centre: [-0.0011000, -0.0049793, 0.0051324], offset: [0.01996048, 0.02847858, 0.00863042], axes: [2, -3, 1], mirror: 1,
        joints: [[4092, -642, -3715, 32291], [0, 0, -8248, 31712], [0, 0, -2058, 32702], [128, -472, -4900, 32395], [0, 0, -8138, 31740], [0, 0, -3645, 32564], [123, 238, -4913, 32395], [0, 0, -8126, 31743], [0, 0, -3648, 32563], [-96, 77, -4265, 32488], [0, 0, -7490, 31899], [0, 0, -3422, 32588], [-196, 617, -3814, 32538], [0, 0, -7058, 31998], [0, 0, -3288, 32602]] },
    // x138_food_0_1 palm part1 right
    HandFit { centre: [-0.0011000, -0.0049793, 0.0051324], offset: [0.02044068, 0.02233551, 0.01339624], axes: [2, -3, 1], mirror: 1,
        joints: [[4111, -353, -4790, 32151], [0, 0, -7841, 31815], [0, 0, -2058, 32702], [128, -472, -4900, 32395], [0, 0, -8138, 31740], [0, 0, -3645, 32564], [123, 238, -4913, 32395], [0, 0, -8126, 31743], [0, 0, -3648, 32563], [-96, 77, -4265, 32488], [0, 0, -7490, 31899], [0, 0, -3422, 32588], [-196, 617, -3814, 32538], [0, 0, -7058, 31998], [0, 0, -3288, 32602]] },
    // x138_food_0_1 palm part2 left
    HandFit { centre: [-0.0011000, -0.0049793, 0.0051324], offset: [0.01995969, 0.02847921, 0.00863313], axes: [2, -3, 1], mirror: 1,
        joints: [[4092, -642, -3714, 32291], [0, 0, -8249, 31712], [0, 0, -2058, 32702], [128, -472, -4900, 32395], [0, 0, -8138, 31740], [0, 0, -3645, 32564], [123, 238, -4913, 32395], [0, 0, -8126, 31743], [0, 0, -3648, 32563], [-96, 77, -4265, 32488], [0, 0, -7490, 31899], [0, 0, -3422, 32588], [-196, 617, -3814, 32538], [0, 0, -7058, 31998], [0, 0, -3288, 32602]] },
    // x138_food_0_1 palm part2 right
    HandFit { centre: [-0.0011000, -0.0049793, 0.0051324], offset: [0.02044067, 0.02233550, 0.01339630], axes: [2, -3, 1], mirror: 1,
        joints: [[4111, -353, -4790, 32151], [0, 0, -7841, 31815], [0, 0, -2058, 32702], [128, -472, -4900, 32395], [0, 0, -8138, 31740], [0, 0, -3645, 32564], [123, 238, -4913, 32395], [0, 0, -8126, 31743], [0, 0, -3648, 32563], [-96, 77, -4265, 32488], [0, 0, -7490, 31899], [0, 0, -3422, 32588], [-196, 617, -3814, 32538], [0, 0, -7058, 31998], [0, 0, -3288, 32602]] },
    // x139_food_0_1 palm part0 left
    HandFit { centre: [-0.0006893, -0.0049850, 0.0051324], offset: [0.01732225, 0.03708807, 0.01157621], axes: [2, -3, 1], mirror: 1,
        joints: [[1650, -506, -3970, 32480], [0, 0, -7772, 31832], [0, 0, -1998, 32706], [107, -455, -3357, 32591], [0, 0, -7416, 31917], [0, 0, -3384, 32592], [27, 102, -3467, 32583], [0, 0, -7410, 31918], [0, 0, -3391, 32591], [-170, -71, -2965, 32632], [0, 0, -6826, 32048], [0, 0, -3181, 32612], [-187, 505, -2787, 32644], [0, 0, -6478, 32120], [0, 0, -3056, 32624]] },
    // x139_food_0_1 palm part0 right
    HandFit { centre: [-0.0006893, -0.0049850, 0.0051324], offset: [0.01729647, 0.03699839, 0.01173742], axes: [2, -3, 1], mirror: 1,
        joints: [[1639, -508, -4026, 32473], [0, 0, -7768, 31833], [0, 0, -1998, 32706], [107, -455, -3357, 32591], [0, 0, -7416, 31917], [0, 0, -3384, 32592], [27, 102, -3467, 32583], [0, 0, -7410, 31918], [0, 0, -3391, 32591], [-170, -71, -2965, 32632], [0, 0, -6826, 32048], [0, 0, -3181, 32612], [-187, 505, -2787, 32644], [0, 0, -6478, 32120], [0, 0, -3056, 32624]] },
    // x139_food_0_1 palm part1 left
    HandFit { centre: [-0.0006893, -0.0049850, 0.0051324], offset: [0.01732371, 0.03708851, 0.01153050], axes: [2, -3, 1], mirror: 1,
        joints: [[1653, -510, -3956, 32481], [0, 0, -7770, 31832], [0, 0, -1998, 32706], [107, -455, -3356, 32591], [0, 0, -7416, 31917], [0, 0, -3384, 32592], [27, 102, -3467, 32583], [0, 0, -7410, 31918], [0, 0, -3391, 32591], [-170, -71, -2965, 32632], [0, 0, -6826, 32048], [0, 0, -3181, 32612], [-187, 505, -2787, 32644], [0, 0, -6478, 32120], [0, 0, -3056, 32624]] },
    // x139_food_0_1 palm part1 right
    HandFit { centre: [-0.0006893, -0.0049850, 0.0051324], offset: [0.01653972, 0.02926077, 0.01608381], axes: [2, -3, 1], mirror: 1,
        joints: [[1589, -310, -4847, 32366], [0, 0, -7654, 31860], [0, 0, -1998, 32706], [107, -455, -3356, 32591], [0, 0, -7416, 31917], [0, 0, -3384, 32592], [27, 102, -3467, 32583], [0, 0, -7410, 31918], [0, 0, -3391, 32591], [-170, -71, -2965, 32632], [0, 0, -6826, 32048], [0, 0, -3181, 32612], [-187, 505, -2787, 32644], [0, 0, -6478, 32120], [0, 0, -3056, 32624]] },
    // x139_food_0_1 palm part2 left
    HandFit { centre: [-0.0006893, -0.0049850, 0.0051324], offset: [0.01732371, 0.03708850, 0.01153050], axes: [2, -3, 1], mirror: 1,
        joints: [[1653, -510, -3956, 32481], [0, 0, -7770, 31832], [0, 0, -1998, 32706], [107, -455, -3356, 32591], [0, 0, -7416, 31917], [0, 0, -3384, 32592], [27, 102, -3467, 32583], [0, 0, -7410, 31918], [0, 0, -3391, 32591], [-170, -71, -2965, 32632], [0, 0, -6826, 32048], [0, 0, -3181, 32612], [-187, 505, -2787, 32644], [0, 0, -6478, 32120], [0, 0, -3056, 32624]] },
    // x139_food_0_1 palm part2 right
    HandFit { centre: [-0.0006893, -0.0049850, 0.0051324], offset: [0.01653966, 0.02926085, 0.01608369], axes: [2, -3, 1], mirror: 1,
        joints: [[1589, -310, -4847, 32366], [0, 0, -7654, 31860], [0, 0, -1998, 32706], [107, -455, -3356, 32591], [0, 0, -7416, 31917], [0, 0, -3384, 32592], [27, 102, -3467, 32583], [0, 0, -7410, 31918], [0, 0, -3391, 32591], [-170, -71, -2965, 32632], [0, 0, -6826, 32048], [0, 0, -3181, 32612], [-187, 505, -2787, 32644], [0, 0, -6478, 32120], [0, 0, -3056, 32624]] },
    // x149_food_0_2 palm base left
    HandFit { centre: [0.0000127, 0.0000000, 0.0056497], offset: [0.02155182, 0.03416066, 0.00733301], axes: [2, -3, 1], mirror: 1,
        joints: [[2388, 89, -5961, 32131], [0, 0, -8225, 31718], [0, 0, -2059, 32702], [302, -101, -2956, 32632], [0, 0, -6468, 32122], [0, 0, -2989, 32630], [-10, -81, -3118, 32618], [0, 0, -6552, 32105], [0, 0, -3029, 32627], [-167, -91, -2845, 32643], [0, 0, -6190, 32177], [0, 0, -2902, 32638], [-201, 436, -2816, 32642], [0, 0, -5988, 32215], [0, 0, -2830, 32645]] },
    // x149_food_0_2 palm base right
    HandFit { centre: [0.0000127, 0.0000000, 0.0056497], offset: [0.02186212, 0.03441157, 0.00697677], axes: [2, -3, 1], mirror: 1,
        joints: [[2427, 129, -5933, 32134], [0, 0, -8225, 31718], [0, 0, -2059, 32702], [302, -101, -2956, 32632], [0, 0, -6468, 32122], [0, 0, -2989, 32630], [-10, -81, -3118, 32618], [0, 0, -6552, 32105], [0, 0, -3029, 32627], [-167, -91, -2845, 32643], [0, 0, -6190, 32177], [0, 0, -2902, 32638], [-201, 436, -2816, 32642], [0, 0, -5988, 32215], [0, 0, -2830, 32645]] },
    // x149_seal_0_1 pinch base left
    HandFit { centre: [-0.0386733, 0.0000000, 0.0058328], offset: [0.05884095, 0.06771782, 0.02873884], axes: [3, 2, 1], mirror: 1,
        joints: [[4911, -4121, -4824, 31770], [0, 0, -4218, 32494], [0, 0, -2695, 32656], [954, -365, -5073, 32356], [0, 0, -14890, 29189], [0, 0, -6364, 32143], [833, 678, -12674, 30198], [0, 0, -19379, 26422], [0, 0, -9922, 31229], [320, 149, -12581, 30253], [0, 0, -17893, 27450], [0, 0, -9344, 31406], [-325, -113, -12926, 30108], [0, 0, -17097, 27953], [0, 0, -8906, 31534]] },
    // x149_seal_0_1 pinch base right
    HandFit { centre: [-0.0386733, 0.0000000, 0.0058328], offset: [0.06083636, 0.07872481, 0.02272511], axes: [3, 2, 1], mirror: 1,
        joints: [[4392, -2502, -6685, 31677], [0, 0, -2528, 32669], [0, 0, -15, 32767], [-2497, 3809, -7473, 31577], [0, 0, -9919, 31230], [0, 0, 0, 32767], [1272, 3143, -13115, 29836], [0, 0, -21650, 24596], [0, 0, -6497, 32117], [399, 157, -12984, 30081], [0, 0, -17923, 27431], [0, 0, -9323, 31413], [-325, -114, -13059, 30050], [0, 0, -17130, 27933], [0, 0, -8921, 31529]] },
    // x151_lid_0_3 pinch base left
    HandFit { centre: [0.0000000, 0.0000000, 0.2380001], offset: [0.04639930, 0.05308760, 0.02716860], axes: [3, 2, 1], mirror: 1,
        joints: [[4835, -3698, -2096, 32128], [0, 0, -3467, 32583], [0, 0, -2868, 32641], [55, 38, -7357, 31930], [0, 0, -13707, 29762], [0, 0, -7025, 32005], [769, 378, -10998, 30854], [0, 0, -15524, 28856], [0, 0, -8050, 31763], [500, 318, -12176, 30415], [0, 0, -16301, 28425], [0, 0, -8515, 31641], [143, 116, -12582, 30254], [0, 0, -16478, 28322], [0, 0, -8631, 31610]] },
    // x152_lid_0_7 pinch base left
    HandFit { centre: [-0.0001778, 0.0000000, 0.2180416], offset: [0.05585107, 0.05829835, 0.01547166], axes: [-2, 3, 1], mirror: 0,
        joints: [[4592, -4679, -3381, 31926], [0, 0, -3850, 32540], [0, 0, -2909, 32638], [17, -185, -6376, 32140], [0, 0, -14447, 29410], [0, 0, -7489, 31900], [56, 28, -13047, 30057], [0, 0, -20343, 25687], [0, 0, -10503, 31038], [-83, -73, -13285, 29953], [0, 0, -18234, 27225], [0, 0, -9493, 31362], [-130, -40, -13230, 29977], [0, 0, -17365, 27787], [0, 0, -9046, 31494]] },
    // x152_lid_0_7 pinch base right
    HandFit { centre: [-0.0001778, 0.0000000, 0.2180416], offset: [0.05604166, 0.05853985, 0.01805965], axes: [-2, 3, 1], mirror: 0,
        joints: [[4772, -4142, -3033, 32009], [0, 0, -3556, 32573], [0, 0, -2854, 32642], [98, -360, -6151, 32182], [0, 0, -14558, 29356], [0, 0, -7814, 31822], [1487, 3311, -12339, 30137], [0, 0, -19949, 25994], [0, 0, -9924, 31228], [201, 171, -13164, 30005], [0, 0, -17332, 27808], [0, 0, -8682, 31596], [-130, -40, -13230, 29977], [0, 0, -17365, 27787], [0, 0, -9046, 31494]] },
    // x153_lid_0_3 pinch base left
    HandFit { centre: [-0.0006851, 0.0000638, 0.2966492], offset: [0.05179531, 0.05691083, 0.02622661], axes: [-2, 3, 1], mirror: 0,
        joints: [[4812, -3566, -1948, 32156], [0, 0, -3078, 32622], [0, 0, -2649, 32660], [140, 135, -6025, 32208], [0, 0, -13902, 29672], [0, 0, -7058, 31998], [824, 384, -13656, 29772], [0, 0, -19115, 26614], [0, 0, -9788, 31271], [252, 265, -11913, 30523], [0, 0, -17209, 27884], [0, 0, -8946, 31522], [-50, 1, -12830, 30151], [0, 0, -16927, 28056], [0, 0, -8815, 31559]] },
    // x153_lid_0_3 pinch base right
    HandFit { centre: [-0.0006851, 0.0000638, 0.2966492], offset: [0.05174479, 0.05703134, 0.02624060], axes: [-2, 3, 1], mirror: 0,
        joints: [[4818, -3562, -1962, 32155], [0, 0, -3093, 32621], [0, 0, -2652, 32660], [137, 132, -5979, 32216], [0, 0, -13920, 29663], [0, 0, -7067, 31996], [822, 382, -13485, 29850], [0, 0, -19101, 26624], [0, 0, -9788, 31271], [297, 253, -12137, 30434], [0, 0, -17298, 27829], [0, 0, -8982, 31512], [-50, 1, -12959, 30095], [0, 0, -16977, 28026], [0, 0, -8839, 31552]] },
    // x154_lid_0_1 pinch base left
    HandFit { centre: [0.0001134, 0.0000000, 0.2582400], offset: [0.04583230, 0.05151250, 0.02292063], axes: [-2, 3, 1], mirror: 0,
        joints: [[5093, -3144, -3990, 31968], [0, 0, -4162, 32502], [0, 0, -2815, 32646], [47, 36, -8289, 31701], [0, 0, -14433, 29417], [0, 0, -7374, 31926], [514, 181, -11231, 30777], [0, 0, -15399, 28923], [0, 0, -7933, 31792], [151, 134, -12162, 30426], [0, 0, -16038, 28574], [0, 0, -8373, 31679], [-156, -41, -12854, 30140], [0, 0, -16372, 28384], [0, 0, -8552, 31631]] },
    // x154_lid_0_1 pinch base right
    HandFit { centre: [0.0001134, 0.0000000, 0.2582400], offset: [0.04583230, 0.05151175, 0.02291784], axes: [-2, 3, 1], mirror: 0,
        joints: [[5093, -3144, -3990, 31968], [0, 0, -4162, 32502], [0, 0, -2815, 32646], [47, 36, -8289, 31701], [0, 0, -14433, 29417], [0, 0, -7374, 31926], [514, 180, -11230, 30778], [0, 0, -15398, 28924], [0, 0, -7933, 31792], [151, 134, -12162, 30426], [0, 0, -16038, 28574], [0, 0, -8373, 31679], [-156, -41, -12854, 30140], [0, 0, -16372, 28384], [0, 0, -8552, 31631]] },
    // x155_lid_0_3 pinch base left
    HandFit { centre: [-0.0106435, 0.0007637, 0.2531387], offset: [0.04839610, 0.05519116, 0.02860503], axes: [3, 2, 1], mirror: 1,
        joints: [[3776, -5201, -2292, 32049], [0, 0, -3166, 32614], [0, 0, -2156, 32696], [257, 282, -5509, 32298], [0, 0, -14303, 29481], [0, 0, -7689, 31852], [1515, 717, -10983, 30826], [0, 0, -16118, 28529], [0, 0, -8363, 31682], [625, 475, -10724, 30952], [0, 0, -15871, 28667], [0, 0, -8373, 31679], [451, 287, -11583, 30647], [0, 0, -16218, 28472], [0, 0, -8545, 31633]] },
    // x155_lid_0_3 pinch base right
    HandFit { centre: [-0.0106435, 0.0007637, 0.2531387], offset: [0.04823510, 0.05499530, 0.02859100], axes: [3, 2, 1], mirror: 1,
        joints: [[3770, -5207, -2273, 32050], [0, 0, -3153, 32615], [0, 0, -2155, 32696], [260, 235, -5613, 32281], [0, 0, -14319, 29473], [0, 0, -7734, 31841], [1515, 717, -10983, 30826], [0, 0, -16118, 28529], [0, 0, -8363, 31682], [625, 475, -10724, 30952], [0, 0, -15871, 28667], [0, 0, -8373, 31679], [451, 287, -11583, 30647], [0, 0, -16218, 28472], [0, 0, -8545, 31633]] },
    // x156_lid_0_3 pinch base left
    HandFit { centre: [0.0000001, 0.0000000, 0.2635202], offset: [0.04809250, 0.05736516, 0.02560456], axes: [-2, 3, 1], mirror: 0,
        joints: [[4928, -3728, -3672, 31969], [0, 0, -3958, 32527], [0, 0, -2762, 32650], [49, 34, -6738, 32067], [0, 0, -14285, 29489], [0, 0, -7331, 31936], [305, 155, -10923, 30891], [0, 0, -15985, 28604], [0, 0, -8284, 31703], [59, 89, -12193, 30414], [0, 0, -16488, 28316], [0, 0, -8606, 31617], [-280, -101, -12963, 30092], [0, 0, -16675, 28207], [0, 0, -8703, 31590]] },
    // x156_lid_0_3 pinch base right
    HandFit { centre: [0.0000001, 0.0000000, 0.2635202], offset: [0.04809250, 0.05736552, 0.02560432], axes: [-2, 3, 1], mirror: 0,
        joints: [[4928, -3729, -3671, 31969], [0, 0, -3958, 32527], [0, 0, -2762, 32650], [49, 34, -6738, 32067], [0, 0, -14286, 29489], [0, 0, -7331, 31936], [305, 155, -10923, 30891], [0, 0, -15985, 28604], [0, 0, -8284, 31703], [59, 89, -12193, 30414], [0, 0, -16488, 28316], [0, 0, -8606, 31617], [-280, -101, -12963, 30092], [0, 0, -16675, 28207], [0, 0, -8703, 31590]] },
    // x157_lid_0_7 pinch base left
    HandFit { centre: [0.0000098, 0.0000000, 0.2729755], offset: [0.04954136, 0.05578019, 0.02767079], axes: [-2, 3, 1], mirror: 0,
        joints: [[4698, -4050, -2094, 32106], [0, 0, -3260, 32604], [0, 0, -2765, 32650], [151, 98, -6459, 32124], [0, 0, -13974, 29638], [0, 0, -7140, 31980], [1064, 306, -13459, 29855], [0, 0, -18132, 27293], [0, 0, -9313, 31416], [443, 322, -12446, 30306], [0, 0, -17106, 27947], [0, 0, -8902, 31535], [28, 58, -12820, 30155], [0, 0, -16893, 28077], [0, 0, -8823, 31557]] },
    // x157_lid_0_7 pinch base right
    HandFit { centre: [0.0000098, 0.0000000, 0.2729755], offset: [0.04959398, 0.05589194, 0.02768485], axes: [-2, 3, 1], mirror: 0,
        joints: [[4689, -4067, -2087, 32106], [0, 0, -3280, 32602], [0, 0, -2794, 32648], [152, 98, -6444, 32127], [0, 0, -13962, 29643], [0, 0, -7137, 31980], [1058, 303, -13452, 29858], [0, 0, -18122, 27300], [0, 0, -9310, 31417], [443, 322, -12446, 30306], [0, 0, -17106, 27947], [0, 0, -8902, 31535], [28, 58, -12820, 30155], [0, 0, -16893, 28077], [0, 0, -8823, 31557]] },
    // x184_lid_0_3 pinch base left
    HandFit { centre: [-0.0632916, 0.0000000, -0.0545684], offset: [0.05000748, 0.05409925, 0.02565296], axes: [2, 1, 3], mirror: 0,
        joints: [[5153, -3126, -3450, 32023], [0, 0, -3870, 32538], [0, 0, -2699, 32656], [200, 155, -7410, 31917], [0, 0, -14793, 29238], [0, 0, -7633, 31866], [688, 488, -13913, 29654], [0, 0, -19016, 26684], [0, 0, -9541, 31347], [384, 126, -13346, 29923], [0, 0, -17297, 27829], [0, 0, -8949, 31521], [-212, -63, -13393, 29904], [0, 0, -16940, 28048], [0, 0, -8820, 31558]] },
    // x184_lid_0_3 pinch base right
    HandFit { centre: [-0.0632916, 0.0000000, -0.0545684], offset: [0.04943346, 0.05470963, 0.02482976], axes: [2, 1, 3], mirror: 0,
        joints: [[5010, -3440, -3184, 32041], [0, 0, -3714, 32556], [0, 0, -2727, 32653], [190, 154, -7905, 31798], [0, 0, -15039, 29112], [0, 0, -7744, 31839], [538, 518, -14044, 29595], [0, 0, -19331, 26457], [0, 0, -10050, 31188], [391, 128, -13487, 29860], [0, 0, -17390, 27772], [0, 0, -8990, 31510], [-212, -63, -13455, 29876], [0, 0, -16980, 28024], [0, 0, -8838, 31553]] },
    // x187_lid_0_1 pinch base left
    HandFit { centre: [-0.0023509, 0.0000000, 0.1565924], offset: [0.04606970, 0.05257090, 0.02792260], axes: [3, 2, 1], mirror: 1,
        joints: [[4843, -3894, -2898, 32042], [0, 0, -3550, 32574], [0, 0, -2700, 32656], [459, 403, -7709, 31841], [0, 0, -14103, 29577], [0, 0, -7187, 31969], [210, 68, -11440, 30704], [0, 0, -15655, 28785], [0, 0, -8111, 31747], [82, 29, -12645, 30229], [0, 0, -16431, 28350], [0, 0, -8564, 31628], [-320, -124, -13221, 29979], [0, 0, -16607, 28247], [0, 0, -8659, 31602]] },
    // x188_lid_0_1 pinch base left
    HandFit { centre: [0.0001543, 0.0001858, 0.1573029], offset: [0.04581298, 0.05100344, 0.02244682], axes: [3, 2, 1], mirror: 1,
        joints: [[4897, -3552, -3547, 32008], [0, 0, -3930, 32530], [0, 0, -2933, 32635], [57, 41, -7616, 31870], [0, 0, -13825, 29708], [0, 0, -7099, 31989], [185, 109, -10062, 31183], [0, 0, -14757, 29256], [0, 0, -7678, 31855], [121, 92, -12151, 30430], [0, 0, -16141, 28516], [0, 0, -8423, 31666], [-139, -40, -12930, 30108], [0, 0, -16607, 28247], [0, 0, -8681, 31596]] },
    // x188_lid_0_1 pinch base right
    HandFit { centre: [0.0001543, 0.0001858, 0.1573029], offset: [0.04586800, 0.05094446, 0.02236826], axes: [3, 2, 1], mirror: 1,
        joints: [[4895, -3491, -3473, 32023], [0, 0, -3873, 32537], [0, 0, -2906, 32638], [57, 41, -7617, 31869], [0, 0, -13826, 29707], [0, 0, -7099, 31989], [187, 110, -10051, 31187], [0, 0, -14748, 29260], [0, 0, -7676, 31855], [121, 92, -12151, 30430], [0, 0, -16141, 28516], [0, 0, -8423, 31666], [-139, -40, -12930, 30108], [0, 0, -16607, 28247], [0, 0, -8681, 31596]] },
    // x193_food_0_6 pinch base left
    HandFit { centre: [0.0000000, 0.0000078, -0.1049655], offset: [0.05178501, 0.05950300, 0.01999834], axes: [2, 1, 3], mirror: 0,
        joints: [[4900, -4524, -2852, 31954], [0, 0, -3802, 32546], [0, 0, -2710, 32655], [9, 261, -8220, 31718], [0, 0, -14623, 29323], [0, 0, -7402, 31920], [240, 136, -13719, 29755], [0, 0, -19498, 26335], [0, 0, -9984, 31209], [29, 21, -13267, 29961], [0, 0, -17796, 27513], [0, 0, -9252, 31434], [-89, -25, -13128, 30022], [0, 0, -17068, 27971], [0, 0, -8891, 31538]] },
    // x193_food_0_6 pinch base right
    HandFit { centre: [0.0000000, 0.0000078, -0.1049655], offset: [0.05165720, 0.05903738, 0.01995993], axes: [2, 1, 3], mirror: 0,
        joints: [[4883, -4525, -2778, 31963], [0, 0, -3750, 32552], [0, 0, -2704, 32655], [12, 262, -7927, 31793], [0, 0, -14468, 29400], [0, 0, -7325, 31938], [240, 131, -13555, 29831], [0, 0, -19435, 26381], [0, 0, -9958, 31217], [40, 20, -13314, 29940], [0, 0, -17814, 27502], [0, 0, -9257, 31432], [-89, -25, -13148, 30013], [0, 0, -17075, 27966], [0, 0, -8894, 31537]] },
    // x193_seal_0_1 pinch base left
    HandFit { centre: [-0.0289157, 0.0000002, 0.0067639], offset: [0.04972903, 0.05344271, 0.03276428], axes: [3, 2, 1], mirror: 1,
        joints: [[4745, -4108, -3988, 31912], [0, 0, -4089, 32511], [0, 0, -2846, 32643], [97, 139, -8386, 31675], [0, 0, -14110, 29573], [0, 0, -7193, 31968], [979, 889, -13200, 29962], [0, 0, -18662, 26933], [0, 0, -9217, 31444], [381, 229, -11944, 30509], [0, 0, -16497, 28311], [0, 0, -8604, 31617], [-81, 8, -12428, 30319], [0, 0, -16422, 28355], [0, 0, -8593, 31620]] },
    // x193_seal_0_1 pinch base right
    HandFit { centre: [-0.0289157, 0.0000002, 0.0067639], offset: [0.05170330, 0.05550626, 0.03287403], axes: [3, 2, 1], mirror: 1,
        joints: [[4090, -3216, -3014, 32211], [0, 0, -3082, 32622], [0, 0, -2230, 32691], [447, 714, -7887, 31792], [0, 0, -14297, 29484], [0, 0, -5257, 32343], [478, 1081, -13098, 30012], [0, 0, -17945, 27416], [0, 0, -9604, 31328], [381, 229, -11944, 30509], [0, 0, -16497, 28311], [0, 0, -8604, 31617], [-81, 8, -12428, 30319], [0, 0, -16422, 28355], [0, 0, -8593, 31620]] },
    // x194_lid_0_3 palm base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1333624], offset: [0.03043036, 0.04146763, -0.00935156], axes: [2, -3, 1], mirror: 1,
        joints: [[2613, -2367, 779, 32567], [0, 0, -6691, 32077], [0, 0, -1651, 32725], [136, -331, -1812, 32715], [0, 0, -5077, 32371], [0, 0, -2407, 32678], [48, 162, -1831, 32715], [0, 0, -5075, 32372], [0, 0, -2418, 32678], [8, 305, -1398, 32736], [0, 0, -4825, 32410], [0, 0, -2364, 32682], [-32, 852, -1194, 32734], [0, 0, -4735, 32423], [0, 0, -2373, 32681]] },
    // x194_lid_0_3 palm base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1333624], offset: [0.02895588, 0.04493582, -0.00930989], axes: [2, -3, 1], mirror: 1,
        joints: [[2124, -2510, -616, 32596], [0, 0, -6560, 32104], [0, 0, -1651, 32725], [136, -331, -1812, 32715], [0, 0, -5077, 32371], [0, 0, -2407, 32678], [48, 162, -1831, 32715], [0, 0, -5075, 32372], [0, 0, -2418, 32678], [8, 305, -1398, 32736], [0, 0, -4825, 32410], [0, 0, -2364, 32682], [-32, 852, -1194, 32734], [0, 0, -4735, 32423], [0, 0, -2373, 32681]] },
    // x195_lid_0_1 pinch base left
    HandFit { centre: [0.0000000, 0.0000000, 0.2087947], offset: [0.04621595, 0.05481851, 0.02355463], axes: [1, -2, 3], mirror: 1,
        joints: [[5110, -3128, -4156, 31945], [0, 0, -4307, 32483], [0, 0, -2922, 32636], [57, 33, -9089, 31481], [0, 0, -14946, 29160], [0, 0, -7608, 31872], [618, 350, -13124, 30015], [0, 0, -16635, 28230], [0, 0, -8530, 31637], [199, 150, -12570, 30259], [0, 0, -16549, 28281], [0, 0, -8645, 31606], [-232, -76, -13013, 30071], [0, 0, -16539, 28287], [0, 0, -8630, 31610]] },
    // x195_lid_0_1 pinch base right
    HandFit { centre: [0.0000000, 0.0000000, 0.2087947], offset: [0.04617667, 0.05479904, 0.02355742], axes: [1, -2, 3], mirror: 1,
        joints: [[5109, -3136, -4160, 31944], [0, 0, -4304, 32483], [0, 0, -2918, 32637], [56, 32, -9102, 31477], [0, 0, -14942, 29162], [0, 0, -7605, 31872], [617, 350, -13127, 30014], [0, 0, -16634, 28231], [0, 0, -8529, 31638], [199, 150, -12571, 30259], [0, 0, -16549, 28281], [0, 0, -8644, 31606], [-232, -76, -13014, 30071], [0, 0, -16539, 28287], [0, 0, -8629, 31610]] },
    // x197_lid_0_1 pinch base left
    HandFit { centre: [0.0000271, 0.0000271, 0.0125002], offset: [0.04558340, 0.05170250, 0.02008100], axes: [-2, 3, 1], mirror: 0,
        joints: [[5294, -2604, -4623, 31898], [0, 0, -4663, 32434], [0, 0, -2926, 32636], [-4, -2, -8544, 31633], [0, 0, -14576, 29347], [0, 0, -7386, 31924], [272, 174, -11025, 30855], [0, 0, -15449, 28897], [0, 0, -7696, 31850], [132, 85, -12372, 30341], [0, 0, -16213, 28475], [0, 0, -8412, 31669], [-236, -73, -12991, 30081], [0, 0, -16422, 28355], [0, 0, -8560, 31629]] },
    // x198_lid_0_7 pinch base left
    HandFit { centre: [0.0646250, 0.0000000, -0.1422747], offset: [0.04932610, 0.05002115, 0.02161983], axes: [2, 1, 3], mirror: 0,
        joints: [[5714, -722, -4595, 31928], [0, 0, -5033, 32378], [0, 0, -3181, 32612], [-46, -18, -8322, 31693], [0, 0, -15374, 28936], [0, 0, -7916, 31797], [558, 280, -9559, 31335], [0, 0, -15533, 28851], [0, 0, -8197, 31725], [311, 192, -11764, 30580], [0, 0, -16417, 28358], [0, 0, -8586, 31622], [-1, 33, -12595, 30250], [0, 0, -16637, 28229], [0, 0, -8699, 31591]] },
    // x198_lid_0_7 pinch base right
    HandFit { centre: [0.0646250, 0.0000000, -0.1422747], offset: [0.04745609, 0.05197810, 0.02138487], axes: [2, 1, 3], mirror: 0,
        joints: [[5215, -2756, -4546, 31910], [0, 0, -4594, 32443], [0, 0, -3043, 32625], [-40, -15, -8595, 31620], [0, 0, -15480, 28880], [0, 0, -7959, 31786], [432, 266, -10456, 31050], [0, 0, -15690, 28766], [0, 0, -8237, 31715], [308, 196, -12185, 30415], [0, 0, -16611, 28245], [0, 0, -8680, 31596], [-1, 33, -12838, 30147], [0, 0, -16746, 28165], [0, 0, -8753, 31576]] },
    // x207_lid_0_1 pinch base left
    HandFit { centre: [0.0000000, 0.0000000, 0.3065132], offset: [0.04626240, 0.05059210, 0.01894500], axes: [3, 2, 1], mirror: 1,
        joints: [[5142, -3089, -4421, 31908], [0, 0, -4467, 32461], [0, 0, -2918, 32637], [-6, -3, -8232, 31716], [0, 0, -14505, 29382], [0, 0, -7416, 31917], [106, 71, -10256, 31120], [0, 0, -15175, 29041], [0, 0, -7942, 31790], [62, 42, -12277, 30380], [0, 0, -16281, 28436], [0, 0, -8497, 31646], [-226, -86, -13080, 30042], [0, 0, -16580, 28263], [0, 0, -8650, 31605]] },
    // x209_lid_0_3 pinch base left
    HandFit { centre: [0.0000002, 0.0000000, 0.1789748], offset: [0.04563430, 0.05120200, 0.02177780], axes: [3, 2, 1], mirror: 1,
        joints: [[5157, -2967, -4052, 31967], [0, 0, -4264, 32488], [0, 0, -2902, 32638], [44, 26, -8348, 31686], [0, 0, -14276, 29493], [0, 0, -7290, 31946], [193, 98, -10719, 30963], [0, 0, -14989, 29138], [0, 0, -7788, 31828], [18, 49, -12193, 30414], [0, 0, -15986, 28603], [0, 0, -8345, 31687], [-277, -107, -12996, 30078], [0, 0, -16326, 28410], [0, 0, -8517, 31641]] },
    // x210_lid_0_1 pinch base left
    HandFit { centre: [-0.0003700, 0.0000000, 0.2615274], offset: [0.04666670, 0.05040890, 0.02091070], axes: [3, 2, 1], mirror: 1,
        joints: [[5083, -3209, -4082, 31951], [0, 0, -4269, 32488], [0, 0, -2855, 32642], [276, 219, -8110, 31746], [0, 0, -14360, 29453], [0, 0, -7371, 31927], [68, 46, -10498, 31040], [0, 0, -15175, 29041], [0, 0, -7928, 31793], [12, 22, -12352, 30350], [0, 0, -16367, 28387], [0, 0, -8541, 31634], [-276, -116, -13266, 29960], [0, 0, -16819, 28121], [0, 0, -8787, 31567]] },
    // x211_lid_0_1 pinch base left
    HandFit { centre: [0.0000001, 0.0000000, 0.2094525], offset: [0.04595510, 0.05004915, 0.02164978], axes: [-2, 3, 1], mirror: 0,
        joints: [[5080, -3264, -3268, 32040], [0, 0, -3755, 32551], [0, 0, -2699, 32656], [-9, -4, -7561, 31883], [0, 0, -13792, 29723], [0, 0, -7033, 32003], [79, 37, -9537, 31348], [0, 0, -14459, 29404], [0, 0, -7472, 31904], [76, 55, -12052, 30470], [0, 0, -16067, 28557], [0, 0, -8374, 31679], [-177, -53, -12883, 30128], [0, 0, -16598, 28252], [0, 0, -8678, 31597]] },
    // x211_lid_0_1 pinch base right
    HandFit { centre: [0.0000001, 0.0000000, 0.2094525], offset: [0.04595510, 0.05005278, 0.02164296], axes: [-2, 3, 1], mirror: 0,
        joints: [[5079, -3267, -3261, 32040], [0, 0, -3751, 32552], [0, 0, -2701, 32655], [-9, -4, -7555, 31884], [0, 0, -13787, 29725], [0, 0, -7032, 32004], [79, 37, -9537, 31348], [0, 0, -14459, 29404], [0, 0, -7472, 31904], [76, 55, -12052, 30470], [0, 0, -16067, 28557], [0, 0, -8374, 31679], [-177, -53, -12883, 30128], [0, 0, -16598, 28252], [0, 0, -8678, 31597]] },
    // x212_lid_0_7 pinch base left
    HandFit { centre: [-0.0003663, 0.0000000, 0.2631755], offset: [0.04626460, 0.05287740, 0.02483000], axes: [-2, 3, 1], mirror: 0,
        joints: [[5224, -3306, -3127, 32026], [0, 0, -3897, 32534], [0, 0, -2846, 32643], [31, 20, -7900, 31800], [0, 0, -14222, 29520], [0, 0, -7267, 31951], [596, 421, -11075, 30830], [0, 0, -15507, 28865], [0, 0, -8034, 31767], [402, 264, -12313, 30362], [0, 0, -16367, 28387], [0, 0, -8529, 31638], [-236, -94, -12994, 30079], [0, 0, -16681, 28203], [0, 0, -8765, 31573]] },
    // x213_lid_0_1 pinch base left
    HandFit { centre: [-0.0030916, 0.0000000, 0.2025042], offset: [0.04930095, 0.05463950, 0.03002273], axes: [2, 1, 3], mirror: 0,
        joints: [[4823, -3768, -2564, 32088], [0, 0, -3109, 32619], [0, 0, -2531, 32669], [183, 155, -7072, 31994], [0, 0, -14438, 29415], [0, 0, -7388, 31923], [940, 650, -12538, 30252], [0, 0, -18008, 27375], [0, 0, -9197, 31450], [459, 207, -12515, 30279], [0, 0, -16762, 28155], [0, 0, -8714, 31587], [-81, 8, -12706, 30203], [0, 0, -16550, 28281], [0, 0, -8641, 31607]] },
    // x213_lid_0_1 pinch base right
    HandFit { centre: [-0.0030916, 0.0000000, 0.2025042], offset: [0.04932289, 0.05451258, 0.02944642], axes: [2, 1, 3], mirror: 0,
        joints: [[4977, -3612, -3020, 32043], [0, 0, -3550, 32574], [0, 0, -2609, 32663], [169, 161, -7194, 31967], [0, 0, -14430, 29418], [0, 0, -7302, 31943], [770, 563, -12666, 30205], [0, 0, -18094, 27318], [0, 0, -9236, 31438], [473, 216, -12539, 30268], [0, 0, -16757, 28158], [0, 0, -8710, 31588], [-81, 8, -12717, 30199], [0, 0, -16547, 28282], [0, 0, -8640, 31607]] },
    // x216_lid_0_1 pinch base left
    HandFit { centre: [0.0000002, 0.0000000, 0.3065404], offset: [0.04626170, 0.05059140, 0.01894400], axes: [3, 2, 1], mirror: 1,
        joints: [[5142, -3089, -4421, 31908], [0, 0, -4468, 32461], [0, 0, -2918, 32637], [-6, -3, -8232, 31716], [0, 0, -14505, 29382], [0, 0, -7416, 31917], [106, 71, -10257, 31120], [0, 0, -15175, 29041], [0, 0, -7942, 31790], [62, 42, -12277, 30380], [0, 0, -16281, 28436], [0, 0, -8497, 31646], [-226, -86, -13080, 30042], [0, 0, -16580, 28263], [0, 0, -8650, 31605]] },
    // x218_food_0_2 pinch base left
    HandFit { centre: [0.0000000, 0.0000000, 0.1059996], offset: [0.04671855, 0.05368630, 0.01902483], axes: [3, 2, 1], mirror: 1,
        joints: [[5141, -3088, -5215, 31789], [0, 0, -5136, 32362], [0, 0, -3428, 32587], [-2, -1, -9450, 31375], [0, 0, -15464, 28889], [0, 0, -7865, 31809], [186, 165, -11058, 30844], [0, 0, -16024, 28581], [0, 0, -8330, 31690], [-48, -2, -12245, 30393], [0, 0, -16372, 28384], [0, 0, -8543, 31634], [-374, -151, -13103, 30030], [0, 0, -16506, 28306], [0, 0, -8597, 31619]] },
    // x218_food_0_2 pinch base right
    HandFit { centre: [0.0000000, 0.0000000, 0.1059996], offset: [0.04686635, 0.05350788, 0.01867794], axes: [3, 2, 1], mirror: 1,
        joints: [[5177, -3044, -5331, 31768], [0, 0, -5205, 32351], [0, 0, -3415, 32589], [-13, -8, -9379, 31396], [0, 0, -15444, 28899], [0, 0, -7850, 31813], [135, 129, -11146, 30812], [0, 0, -16141, 28516], [0, 0, -8388, 31675], [-48, -2, -12282, 30378], [0, 0, -16411, 28361], [0, 0, -8561, 31629], [-374, -151, -13119, 30023], [0, 0, -16523, 28296], [0, 0, -8604, 31617]] },
    // x218_seal_0_1 pinch base left
    HandFit { centre: [-0.0161738, 0.0000000, 0.1227792], offset: [0.06104633, 0.05824493, 0.03387464], axes: [3, 2, 1], mirror: 1,
        joints: [[4307, -4240, -2458, 32111], [0, 0, -3390, 32591], [0, 0, -2945, 32634], [144, 51, -7497, 31898], [0, 0, -13933, 29657], [0, 0, -6994, 32012], [865, 535, -12937, 30088], [0, 0, -18723, 26891], [0, 0, -9416, 31385], [479, 267, -12475, 30294], [0, 0, -17042, 27987], [0, 0, -8847, 31550], [-65, 15, -12658, 30223], [0, 0, -16726, 28176], [0, 0, -8732, 31582]] },
    // x218_seal_0_1 pinch base right
    HandFit { centre: [-0.0161738, 0.0000000, 0.1227792], offset: [0.04931419, 0.05502598, 0.03353159], axes: [3, 2, 1], mirror: 1,
        joints: [[4872, -3775, -4070, 31924], [0, 0, -4145, 32504], [0, 0, -2794, 32648], [-102, 34, -8358, 31683], [0, 0, -13870, 29687], [0, 0, -6869, 32039], [911, 447, -13398, 29885], [0, 0, -19139, 26596], [0, 0, -9570, 31338], [506, 276, -12754, 30178], [0, 0, -17113, 27943], [0, 0, -8879, 31541], [-65, 15, -12819, 30155], [0, 0, -16766, 28153], [0, 0, -8751, 31577]] },
    // x221_food_0_2 pinch base left
    HandFit { centre: [0.0001163, -0.0009711, 0.0619379], offset: [0.04629272, 0.05039357, 0.01893221], axes: [3, 1, -2], mirror: 2,
        joints: [[5073, -3208, -3934, 31971], [0, 0, -4143, 32504], [0, 0, -2845, 32643], [4, 3, -7952, 31788], [0, 0, -14178, 29541], [0, 0, -7249, 31955], [27, 290, -9718, 31291], [0, 0, -14620, 29325], [0, 0, -7499, 31897], [75, 55, -12138, 30436], [0, 0, -16158, 28506], [0, 0, -8434, 31663], [-156, -52, -13001, 30077], [0, 0, -16655, 28219], [0, 0, -8702, 31590]] },
    // x221_food_0_2 pinch base right
    HandFit { centre: [0.0001163, -0.0009711, 0.0619379], offset: [0.04602360, 0.04991970, 0.01899670], axes: [3, 1, -2], mirror: 2,
        joints: [[5060, -3217, -3866, 31981], [0, 0, -4094, 32510], [0, 0, -2837, 32644], [4, 3, -7947, 31789], [0, 0, -14175, 29542], [0, 0, -7248, 31955], [81, 55, -9785, 31272], [0, 0, -14679, 29295], [0, 0, -7685, 31853], [75, 55, -12138, 30436], [0, 0, -16158, 28506], [0, 0, -8434, 31663], [-156, -52, -13001, 30077], [0, 0, -16655, 28219], [0, 0, -8702, 31590]] },
    // x221_food_1_2 pinch base left
    HandFit { centre: [-0.0188265, -0.0006845, 0.0299369], offset: [0.04887495, 0.05419302, 0.02599038], axes: [1, 3, 2], mirror: 2,
        joints: [[6071, -4072, -3216, 31779], [0, 0, -3730, 32554], [0, 0, -2700, 32656], [80, 106, -6933, 32025], [0, 0, -14169, 29545], [0, 0, -7354, 31931], [1022, 424, -11756, 30566], [0, 0, -15323, 28963], [0, 0, -7998, 31776], [542, 337, -12217, 30398], [0, 0, -16282, 28435], [0, 0, -8503, 31644], [-58, 18, -12390, 30334], [0, 0, -16295, 28428], [0, 0, -8597, 31619]] },
    // x221_food_1_2 pinch base right
    HandFit { centre: [-0.0188265, -0.0006845, 0.0299369], offset: [0.04941645, 0.05426137, 0.02616969], axes: [1, 3, 2], mirror: 2,
        joints: [[6055, -4182, -3276, 31762], [0, 0, -3690, 32559], [0, 0, -2620, 32662], [84, 109, -6864, 32040], [0, 0, -14117, 29570], [0, 0, -7343, 31934], [1036, 366, -11921, 30502], [0, 0, -16003, 28593], [0, 0, -8228, 31717], [542, 337, -12217, 30398], [0, 0, -16282, 28435], [0, 0, -8503, 31644], [-58, 18, -12390, 30334], [0, 0, -16295, 28428], [0, 0, -8597, 31619]] },
    // x221_food_2_2 pinch base left
    HandFit { centre: [0.0188859, -0.0006245, 0.0299369], offset: [0.04760630, 0.05263790, 0.02578290], axes: [3, 1, -2], mirror: 2,
        joints: [[4886, -3726, -3255, 32021], [0, 0, -3688, 32559], [0, 0, -2618, 32662], [299, 167, -7057, 31996], [0, 0, -14434, 29417], [0, 0, -7518, 31893], [528, 220, -10595, 31002], [0, 0, -15551, 28842], [0, 0, -8107, 31748], [279, 187, -12016, 30483], [0, 0, -16303, 28423], [0, 0, -8521, 31640], [-79, 9, -12660, 30222], [0, 0, -16449, 28339], [0, 0, -8600, 31618]] },
    // x221_seal_0_1 pinch base left
    HandFit { centre: [-0.0281740, 0.0000000, 0.1117791], offset: [0.05190313, 0.05230288, 0.01660373], axes: [3, 2, 1], mirror: 1,
        joints: [[4445, -5195, -3453, 31859], [0, 0, -3780, 32548], [0, 0, -2811, 32646], [-199, 0, -8116, 31745], [0, 0, -11921, 30522], [0, 0, -5713, 32265], [-272, -114, -15244, 29003], [0, 0, -20941, 25202], [0, 0, -10443, 31058], [55, 118, -14255, 29504], [0, 0, -18844, 26806], [0, 0, -9868, 31246], [-103, -32, -13867, 29688], [0, 0, -17822, 27496], [0, 0, -9265, 31430]] },
    // x221_seal_0_1 pinch base right
    HandFit { centre: [-0.0281740, 0.0000000, 0.1117791], offset: [0.05077412, 0.05718894, 0.01273047], axes: [3, 2, 1], mirror: 1,
        joints: [[4582, -4400, -3663, 31936], [0, 0, -4254, 32490], [0, 0, -2887, 32640], [-1276, -739, -7435, 31878], [0, 0, -10908, 30898], [0, 0, -5145, 32361], [187, 185, -15297, 28976], [0, 0, -21267, 24927], [0, 0, -9737, 31287], [685, 778, -14488, 29372], [0, 0, -18096, 27317], [0, 0, -10135, 31160], [-103, -32, -13867, 29688], [0, 0, -17822, 27496], [0, 0, -9265, 31430]] },
    // x222_lid_0_1 pinch base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0105004], offset: [0.04583250, 0.05094690, 0.01848730], axes: [-2, 3, 1], mirror: 0,
        joints: [[5063, -3173, -4683, 31875], [0, 0, -4618, 32440], [0, 0, -2976, 32632], [4, 3, -8576, 31625], [0, 0, -14478, 29395], [0, 0, -7382, 31925], [111, 58, -10473, 31048], [0, 0, -14881, 29193], [0, 0, -7705, 31848], [42, 48, -12355, 30348], [0, 0, -16208, 28478], [0, 0, -8449, 31659], [-214, -81, -13160, 30007], [0, 0, -16703, 28190], [0, 0, -8723, 31585]] },
    // x223_food_0_2 palm base left
    HandFit { centre: [-0.0033352, -0.0009239, 0.0185000], offset: [0.02185223, 0.03626182, 0.01347858], axes: [2, -3, 1], mirror: 1,
        joints: [[-110, -2007, -4879, 32339], [0, 0, -5819, 32246], [0, 0, -1973, 32708], [233, -238, -2946, 32633], [0, 0, -7569, 31881], [0, 0, -3485, 32581], [78, 242, -3284, 32601], [0, 0, -7576, 31879], [0, 0, -3474, 32582], [-128, -8, -3037, 32626], [0, 0, -7014, 32008], [0, 0, -3247, 32606], [-203, 495, -2747, 32647], [0, 0, -6601, 32095], [0, 0, -3109, 32619]] },
    // x223_food_0_2 palm base right
    HandFit { centre: [-0.0033352, -0.0009239, 0.0185000], offset: [0.02331847, 0.03325139, 0.01383338], axes: [2, -3, 1], mirror: 1,
        joints: [[371, -149, -5554, 32290], [0, 0, -6048, 32204], [0, 0, -1973, 32708], [233, -238, -2945, 32633], [0, 0, -7569, 31881], [0, 0, -3485, 32581], [78, 242, -3284, 32601], [0, 0, -7576, 31879], [0, 0, -3474, 32582], [-128, -8, -3037, 32626], [0, 0, -7014, 32008], [0, 0, -3247, 32606], [-203, 495, -2747, 32647], [0, 0, -6601, 32095], [0, 0, -3109, 32619]] },
    // x223_seal_0_1 pinch base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0844472], offset: [0.04756089, 0.05009998, 0.02200557], axes: [3, 2, 1], mirror: 1,
        joints: [[4543, -4673, -3053, 31967], [0, 0, -3678, 32560], [0, 0, -2752, 32651], [29, 20, -6644, 32086], [0, 0, -13853, 29695], [0, 0, -7101, 31988], [126, 77, -8642, 31606], [0, 0, -14438, 29415], [0, 0, -7563, 31882], [316, 81, -11985, 30495], [0, 0, -16165, 28502], [0, 0, -8426, 31665], [35, 40, -12741, 30188], [0, 0, -16584, 28260], [0, 0, -8674, 31598]] },
    // x223_seal_0_1 pinch base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0844472], offset: [0.04750919, 0.05015081, 0.02220835], axes: [3, 2, 1], mirror: 1,
        joints: [[4575, -4795, -3111, 31939], [0, 0, -3634, 32565], [0, 0, -2773, 32649], [35, 25, -6677, 32079], [0, 0, -13866, 29688], [0, 0, -7107, 31987], [126, 77, -8654, 31603], [0, 0, -14443, 29412], [0, 0, -7565, 31882], [316, 81, -11989, 30493], [0, 0, -16167, 28501], [0, 0, -8427, 31665], [35, 40, -12743, 30188], [0, 0, -16585, 28260], [0, 0, -8675, 31598]] },
    // x224_food_0_2 palm base left
    HandFit { centre: [-0.0033352, -0.0009239, 0.0185000], offset: [0.02396160, 0.03185551, 0.01283406], axes: [2, -3, 1], mirror: 1,
        joints: [[512, 596, -4761, 32410], [0, 0, -5764, 32256], [0, 0, -1973, 32708], [233, -238, -2945, 32633], [0, 0, -7569, 31881], [0, 0, -3485, 32581], [78, 242, -3284, 32601], [0, 0, -7576, 31879], [0, 0, -3474, 32582], [-128, -8, -3037, 32626], [0, 0, -7014, 32008], [0, 0, -3247, 32606], [-203, 495, -2747, 32647], [0, 0, -6601, 32095], [0, 0, -3109, 32619]] },
    // x224_seal_0_1 pinch base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0844472], offset: [0.04695720, 0.04921406, 0.02345976], axes: [3, 2, 1], mirror: 1,
        joints: [[4237, -5262, -2495, 31966], [0, 0, -3066, 32623], [0, 0, -2703, 32655], [57, 45, -5961, 32220], [0, 0, -13430, 29888], [0, 0, -6911, 32030], [127, 76, -8290, 31701], [0, 0, -14237, 29512], [0, 0, -7469, 31904], [601, 48, -11611, 30635], [0, 0, -15944, 28626], [0, 0, -8309, 31696], [35, 40, -12543, 30271], [0, 0, -16481, 28320], [0, 0, -8624, 31612]] },
    // x224_seal_0_1 pinch base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0844472], offset: [0.04653205, 0.04999071, 0.02312882], axes: [3, 2, 1], mirror: 1,
        joints: [[4235, -5235, -2546, 31966], [0, 0, -3338, 32597], [0, 0, -2710, 32655], [95, 83, -5855, 32239], [0, 0, -13329, 29933], [0, 0, -6855, 32042], [159, 106, -8197, 31725], [0, 0, -14133, 29562], [0, 0, -7425, 31915], [597, 209, -11854, 30541], [0, 0, -15991, 28600], [0, 0, -8332, 31690], [35, 40, -12673, 30217], [0, 0, -16517, 28300], [0, 0, -8641, 31607]] },
    // x225_food_0_2 palm base left
    HandFit { centre: [0.0005899, 0.0002618, 0.0765002], offset: [0.01865432, 0.01537393, 0.00376668], axes: [2, -3, 1], mirror: 1,
        joints: [[4270, -6318, -5290, 31425], [0, 0, -12579, 30256], [0, 0, -3589, 32570], [411, -154, -6337, 32145], [0, 0, -10106, 31170], [0, 0, -4540, 32451], [194, 358, -6226, 32167], [0, 0, -9976, 31212], [0, 0, -4471, 32461], [-17, 264, -5182, 32354], [0, 0, -8973, 31514], [0, 0, -4083, 32512], [-170, 706, -4393, 32463], [0, 0, -8259, 31709], [0, 0, -3835, 32542]] },
    // x225_food_0_2 palm base right
    HandFit { centre: [0.0005899, 0.0002618, 0.0765002], offset: [0.02102380, 0.01712330, 0.00006730], axes: [2, -3, 1], mirror: 1,
        joints: [[4680, -5985, -5254, 31438], [0, 0, -12579, 30256], [0, 0, -3589, 32570], [411, -154, -6337, 32145], [0, 0, -10106, 31170], [0, 0, -4540, 32451], [194, 358, -6227, 32167], [0, 0, -9976, 31212], [0, 0, -4471, 32461], [-17, 264, -5184, 32353], [0, 0, -8973, 31514], [0, 0, -4083, 32512], [-171, 706, -4398, 32462], [0, 0, -8259, 31709], [0, 0, -3835, 32542]] },
    // x225_seal_0_1 pinch base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0844472], offset: [0.04706356, 0.05013361, 0.02482135], axes: [3, 2, 1], mirror: 1,
        joints: [[3993, -5426, -2020, 32003], [0, 0, -2657, 32659], [0, 0, -2779, 32649], [93, 80, -5255, 32343], [0, 0, -12905, 30119], [0, 0, -6671, 32081], [263, 176, -7876, 31805], [0, 0, -13828, 29706], [0, 0, -7231, 31959], [839, 398, -11439, 30692], [0, 0, -15498, 28870], [0, 0, -7965, 31784], [35, 40, -12428, 30319], [0, 0, -16306, 28422], [0, 0, -8536, 31636]] },
    // x225_seal_0_1 pinch base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0844472], offset: [0.04691902, 0.04936886, 0.02482081], axes: [3, 2, 1], mirror: 1,
        joints: [[3933, -5798, -2076, 31942], [0, 0, -2827, 32645], [0, 0, -2812, 32646], [65, 53, -5354, 32326], [0, 0, -13055, 30054], [0, 0, -6728, 32069], [174, 117, -7875, 31806], [0, 0, -13949, 29650], [0, 0, -7331, 31936], [838, 417, -11456, 30685], [0, 0, -15793, 28710], [0, 0, -8247, 31712], [35, 40, -12447, 30311], [0, 0, -16377, 28381], [0, 0, -8571, 31626]] },
    // x226_seal_0_3 tray base left
    HandFit { centre: [0.0000000, -0.0157500, 0.0760000], offset: [0.03363193, 0.02914743, -0.00368108], axes: [-3, 1, 2], mirror: 0,
        joints: [[700, 661, 5094, 32354], [0, 0, -3599, 32569], [0, 0, -1697, 32723], [56, -595, -3296, 32595], [0, 0, -6110, 32192], [0, 0, -2935, 32635], [56, 156, -4480, 32459], [0, 0, -6634, 32089], [0, 0, -3140, 32616], [8, 364, -3153, 32613], [0, 0, -5979, 32217], [0, 0, -2886, 32640], [-58, 880, -2534, 32657], [0, 0, -5724, 32263], [0, 0, -2844, 32643]] },
    // x226_seal_0_3 tray base right
    HandFit { centre: [0.0000000, -0.0157500, 0.0760000], offset: [0.03423369, 0.02944907, -0.00189947], axes: [-3, 1, 2], mirror: 0,
        joints: [[803, 576, 4749, 32406], [0, 0, -3595, 32569], [0, 0, -1697, 32723], [68, -667, -3322, 32591], [0, 0, -6100, 32194], [0, 0, -2919, 32637], [43, 125, -4500, 32456], [0, 0, -6624, 32091], [0, 0, -3087, 32621], [63, 245, -3134, 32616], [0, 0, -5984, 32216], [0, 0, -2916, 32637], [-59, 880, -2570, 32654], [0, 0, -5749, 32259], [0, 0, -2855, 32642]] },
    // z061_1 bar base left
    HandFit { centre: [-0.0287646, 0.0001337, 0.0116195], offset: [0.03390850, 0.03782165, 0.00678551], axes: [3, 2, 1], mirror: 1,
        joints: [[-1915, -5961, 577, 32158], [0, 0, -14121, 29568], [0, 0, -14394, 29436], [-57, -29, -9454, 31373], [0, 0, -15737, 28740], [0, 0, -8483, 31650], [51, 76, -9537, 31348], [0, 0, -16892, 28077], [0, 0, -9490, 31363], [-541, -477, -6638, 32079], [0, 0, -16422, 28355], [0, 0, -8918, 31530], [-1594, -314, -9873, 31202], [0, 0, -23109, 23230], [0, 0, -12658, 30223]] },
    // z061_1 bar base right
    HandFit { centre: [-0.0287646, 0.0001337, 0.0116195], offset: [0.03323451, 0.03820966, 0.00629692], axes: [3, 2, 1], mirror: 1,
        joints: [[-2011, -5517, 1147, 32216], [0, 0, -14179, 29540], [0, 0, -14323, 29471], [-60, -18, -9408, 31387], [0, 0, -15696, 28763], [0, 0, -8409, 31670], [-31, -373, -9540, 31345], [0, 0, -16814, 28124], [0, 0, -9348, 31405], [-886, -791, -6769, 32038], [0, 0, -16519, 28299], [0, 0, -8973, 31514], [-1607, -313, -9826, 31216], [0, 0, -23206, 23133], [0, 0, -12679, 30215]] },
    // z061_2 pinch base left
    HandFit { centre: [-0.0457646, 0.0000381, 0.0116177], offset: [0.05674335, 0.05340411, 0.02262191], axes: [3, 2, 1], mirror: 1,
        joints: [[4395, -4616, -1978, 32080], [0, 0, -2915, 32637], [0, 0, -2470, 32674], [198, 70, -5737, 32260], [0, 0, -14561, 29354], [0, 0, -7397, 31921], [350, 455, -13577, 29816], [0, 0, -20772, 25342], [0, 0, -10783, 30942], [-149, -244, -12230, 30398], [0, 0, -18434, 27090], [0, 0, -9751, 31283], [-140, -50, -13095, 30036], [0, 0, -17633, 27618], [0, 0, -9204, 31448]] },
    // z061_2 pinch base right
    HandFit { centre: [-0.0457646, 0.0000381, 0.0116177], offset: [0.05674485, 0.05348377, 0.02268288], axes: [3, 2, 1], mirror: 1,
        joints: [[4388, -4663, -1990, 32074], [0, 0, -2931, 32636], [0, 0, -2482, 32673], [198, 70, -5718, 32263], [0, 0, -14550, 29360], [0, 0, -7394, 31922], [350, 455, -13577, 29816], [0, 0, -20772, 25342], [0, 0, -10783, 30942], [-149, -244, -12230, 30398], [0, 0, -18434, 27090], [0, 0, -9751, 31283], [-140, -50, -13095, 30036], [0, 0, -17633, 27618], [0, 0, -9204, 31448]] },
    // z080_1 round base left
    HandFit { centre: [-0.0102281, 0.0000100, 0.0340422], offset: [0.04112520, 0.02343790, 0.00856820], axes: [1, -2, 3], mirror: 1,
        joints: [[-5084, -12285, -2972, 29801], [0, 0, -12062, 30466], [0, 0, -6649, 32085], [-133, -80, -9831, 31257], [0, 0, -15638, 28794], [0, 0, -8093, 31752], [5, -189, -10210, 31135], [0, 0, -15588, 28822], [0, 0, -8090, 31753], [-119, -29, -9619, 31323], [0, 0, -15140, 29060], [0, 0, -7964, 31784], [71, 24, -11723, 30598], [0, 0, -16306, 28422], [0, 0, -8496, 31646]] },
    // z080_2 round base left
    HandFit { centre: [-0.0207281, 0.0000976, 0.0338521], offset: [0.01937292, 0.03148145, 0.00818429], axes: [1, -2, 3], mirror: 1,
        joints: [[-4228, 590, 1227, 32465], [0, 0, -13389, 29907], [0, 0, -14730, 29270], [-1936, -1054, -10924, 30814], [0, 0, -18633, 26953], [0, 0, -10612, 31001], [-38, -31, -9411, 31387], [0, 0, -19092, 26630], [0, 0, -10511, 31035], [1074, 805, -9369, 31370], [0, 0, -18169, 27268], [0, 0, -10324, 31098], [1267, 618, -9255, 31401], [0, 0, -18604, 26974], [0, 0, -10219, 31133]] },
    // z080_2 round base right
    HandFit { centre: [-0.0207281, 0.0000976, 0.0338521], offset: [0.01839305, 0.03188435, 0.00792396], axes: [1, -2, 3], mirror: 1,
        joints: [[-4440, 190, 860, 32453], [0, 0, -13498, 29858], [0, 0, -14447, 29410], [-2004, -1093, -11088, 30749], [0, 0, -18812, 26829], [0, 0, -10693, 30973], [-33, -29, -9368, 31399], [0, 0, -19135, 26599], [0, 0, -10565, 31017], [948, 702, -9286, 31401], [0, 0, -18170, 27268], [0, 0, -10171, 31149], [1382, 696, -9249, 31396], [0, 0, -18658, 26936], [0, 0, -10261, 31119]] },
    // z081_1 tray base left
    HandFit { centre: [0.0296065, -0.0001084, 0.0034115], offset: [0.02287614, 0.04127745, -0.01422117], axes: [3, 2, 1], mirror: 0,
        joints: [[3580, -3896, 1303, 32311], [0, 0, -3307, 32600], [0, 0, -1705, 32723], [163, -491, -8695, 31588], [0, 0, -6809, 32052], [0, 0, -3113, 32619], [-117, -386, -7266, 31949], [0, 0, -6916, 32029], [0, 0, -3072, 32623], [-73, 95, -4010, 32520], [0, 0, -6001, 32213], [0, 0, -2808, 32646], [5, 975, -2396, 32665], [0, 0, -5362, 32325], [0, 0, -2609, 32663]] },
    // z081_1 tray base right
    HandFit { centre: [0.0296065, -0.0001084, 0.0034115], offset: [0.02744334, 0.03804271, -0.01897744], axes: [3, 2, 1], mirror: 0,
        joints: [[3732, -2991, 3053, 32272], [0, 0, -3455, 32584], [0, 0, -1705, 32723], [121, -488, -4093, 32506], [0, 0, -6263, 32163], [0, 0, -2921, 32637], [-169, -465, -5900, 32228], [0, 0, -7017, 32007], [0, 0, -3101, 32620], [-33, 212, -5596, 32285], [0, 0, -6801, 32053], [0, 0, -3065, 32623], [-61, 946, -4028, 32505], [0, 0, -6261, 32163], [0, 0, -3003, 32629]] },
    // z081_2 tray base left
    HandFit { centre: [0.0572472, -0.0001084, 0.0034123], offset: [0.02669241, 0.03916910, -0.00624956], axes: [3, 2, 1], mirror: 0,
        joints: [[3885, -3796, 1404, 32283], [0, 0, -4090, 32511], [0, 0, -1798, 32718], [579, 476, -6174, 32171], [0, 0, -7184, 31970], [0, 0, -3233, 32607], [-3, -44, -5534, 32296], [0, 0, -7074, 31994], [0, 0, -3166, 32614], [-5, 308, -3461, 32582], [0, 0, -6221, 32171], [0, 0, -2940, 32635], [-291, 402, -3196, 32607], [0, 0, -6226, 32170], [0, 0, -3039, 32626]] },
    // z081_2 tray base right
    HandFit { centre: [0.0572472, -0.0001084, 0.0034123], offset: [0.02246879, 0.03746994, -0.00322989], axes: [3, 2, 1], mirror: 0,
        joints: [[3472, -4761, 1175, 32211], [0, 0, -4090, 32511], [0, 0, -1798, 32718], [587, 474, -5191, 32344], [0, 0, -7053, 31999], [0, 0, -3198, 32611], [-41, -136, -4213, 32495], [0, 0, -6777, 32058], [0, 0, -3122, 32618], [-2, 320, -4256, 32488], [0, 0, -6585, 32099], [0, 0, -3051, 32625], [-295, 399, -3556, 32570], [0, 0, -6384, 32139], [0, 0, -3099, 32620]] },
    // z082_1 tray base left
    HandFit { centre: [0.0295988, -0.0001084, 0.0034116], offset: [0.02138098, 0.03319806, -0.01415824], axes: [3, 2, 1], mirror: 0,
        joints: [[4399, 93, 5327, 32030], [0, 0, -5239, 32345], [0, 0, -1750, 32720], [322, -275, -10849, 30916], [0, 0, -6812, 32051], [0, 0, -3092, 32621], [68, -400, -8815, 31556], [0, 0, -7226, 31960], [0, 0, -3086, 32621], [-57, 154, -5000, 32383], [0, 0, -6243, 32167], [0, 0, -2854, 32642], [-126, 1126, -2923, 32617], [0, 0, -4317, 32481], [0, 0, -1604, 32728]] },
    // z082_1 tray base right
    HandFit { centre: [0.0295988, -0.0001084, 0.0034116], offset: [0.02702755, 0.03690784, -0.01867432], axes: [3, 2, 1], mirror: 0,
        joints: [[3682, -2418, 3439, 32287], [0, 0, -3417, 32588], [0, 0, -1750, 32720], [120, -489, -4176, 32496], [0, 0, -6251, 32165], [0, 0, -2916, 32637], [-186, -511, -6058, 32198], [0, 0, -7033, 32003], [0, 0, -3095, 32620], [-26, 223, -5741, 32259], [0, 0, -6697, 32075], [0, 0, -3011, 32628], [-82, 912, -4035, 32505], [0, 0, -6046, 32204], [0, 0, -2875, 32641]] },
    // z082_2 tray base left
    HandFit { centre: [0.0572485, -0.0001084, 0.0034123], offset: [0.02715159, 0.03795395, -0.00524926], axes: [3, 2, 1], mirror: 0,
        joints: [[4782, -2460, 296, 32321], [0, 0, -4091, 32511], [0, 0, -1798, 32718], [531, 423, -6528, 32103], [0, 0, -6890, 32035], [0, 0, -3319, 32598], [37, 9, -5655, 32275], [0, 0, -7113, 31986], [0, 0, -3201, 32610], [-14, 288, -3739, 32552], [0, 0, -6328, 32150], [0, 0, -2980, 32631], [-292, 401, -3320, 32595], [0, 0, -6273, 32161], [0, 0, -3058, 32624]] },
    // z082_2 tray base right
    HandFit { centre: [0.0572485, -0.0001084, 0.0034123], offset: [0.02252050, 0.03733699, -0.00309594], axes: [3, 2, 1], mirror: 0,
        joints: [[3466, -4758, 1194, 32212], [0, 0, -4090, 32511], [0, 0, -1798, 32718], [635, 536, -5050, 32365], [0, 0, -7051, 31999], [0, 0, -3207, 32610], [-46, -149, -4247, 32490], [0, 0, -6796, 32054], [0, 0, -3127, 32617], [-3, 318, -4275, 32485], [0, 0, -6585, 32099], [0, 0, -3051, 32625], [-295, 399, -3564, 32569], [0, 0, -6384, 32139], [0, 0, -3098, 32620]] },
    // z083_1 tray base left
    HandFit { centre: [0.0296208, -0.0001084, 0.0034116], offset: [0.02186911, 0.04150684, -0.01371174], axes: [3, 2, 1], mirror: 0,
        joints: [[3303, -4657, 2024, 32202], [0, 0, -3145, 32616], [0, 0, -1711, 32722], [121, -553, -8541, 31629], [0, 0, -6735, 32067], [0, 0, -3060, 32624], [-71, -314, -7123, 31982], [0, 0, -6924, 32027], [0, 0, -3089, 32621], [-73, 66, -3724, 32554], [0, 0, -6034, 32207], [0, 0, -2877, 32640], [-22, 900, -2080, 32689], [0, 0, -5462, 32309], [0, 0, -2696, 32656]] },
    // z083_1 tray base right
    HandFit { centre: [0.0296208, -0.0001084, 0.0034116], offset: [0.02748771, 0.03932131, -0.01803510], axes: [3, 2, 1], mirror: 0,
        joints: [[3694, -2984, 3365, 32246], [0, 0, -3343, 32596], [0, 0, -1711, 32722], [74, -535, -4135, 32501], [0, 0, -6287, 32158], [0, 0, -2941, 32635], [-166, -473, -5964, 32216], [0, 0, -7136, 31981], [0, 0, -3156, 32615], [-33, 215, -5584, 32287], [0, 0, -6968, 32018], [0, 0, -3158, 32614], [-62, 945, -4028, 32505], [0, 0, -6369, 32142], [0, 0, -3055, 32624]] },
    // z083_2 tray base left
    HandFit { centre: [0.0572481, -0.0001084, 0.0034123], offset: [0.02633855, 0.03674789, -0.00602414], axes: [3, 2, 1], mirror: 0,
        joints: [[4455, -3300, 2005, 32232], [0, 0, -4042, 32517], [0, 0, -1739, 32721], [603, 464, -6698, 32066], [0, 0, -7250, 31955], [0, 0, -3250, 32605], [26, 73, -5920, 32228], [0, 0, -7007, 32009], [0, 0, -3159, 32614], [-24, 266, -4231, 32492], [0, 0, -6323, 32151], [0, 0, -2974, 32632], [-226, 507, -3837, 32537], [0, 0, -6290, 32158], [0, 0, -3025, 32627]] },
    // z083_2 tray base right
    HandFit { centre: [0.0572481, -0.0001084, 0.0034123], offset: [0.02203837, 0.03675875, -0.00233765], axes: [3, 2, 1], mirror: 0,
        joints: [[3724, -4921, 1169, 32159], [0, 0, -4042, 32517], [0, 0, -1739, 32721], [730, 662, -5712, 32250], [0, 0, -7159, 31975], [0, 0, -3225, 32608], [49, -103, -4589, 32444], [0, 0, -6430, 32130], [0, 0, -3133, 32617], [-9, 306, -4462, 32460], [0, 0, -6445, 32127], [0, 0, -3007, 32629], [-228, 507, -3944, 32524], [0, 0, -6332, 32149], [0, 0, -3039, 32626]] },
    // z084_1 bar base left
    HandFit { centre: [-0.0281891, 0.0012926, 0.0210000], offset: [0.04597116, 0.03642990, 0.01137070], axes: [3, 2, 1], mirror: 1,
        joints: [[-1932, -9557, -2668, 31169], [0, 0, -12488, 30294], [0, 0, -8504, 31644], [97, 63, -8491, 31647], [0, 0, -14956, 29155], [0, 0, -7720, 31845], [41, 26, -9431, 31380], [0, 0, -15502, 28868], [0, 0, -8006, 31774], [-211, -142, -8360, 31682], [0, 0, -14618, 29326], [0, 0, -7625, 31867], [-497, -352, -6712, 32066], [0, 0, -13491, 29861], [0, 0, -7216, 31963]] },
    // z084_1 bar base right
    HandFit { centre: [-0.0281891, 0.0012926, 0.0210000], offset: [0.04663788, 0.03817665, 0.01161352], axes: [3, 2, 1], mirror: 1,
        joints: [[-2033, -9778, -2559, 31103], [0, 0, -12446, 30311], [0, 0, -8502, 31645], [122, 84, -8630, 31610], [0, 0, -15115, 29073], [0, 0, -7799, 31825], [70, 46, -9886, 31240], [0, 0, -15948, 28624], [0, 0, -8240, 31714], [-255, -171, -7640, 31862], [0, 0, -14258, 29502], [0, 0, -7487, 31900], [-469, -286, -7160, 31971], [0, 0, -13958, 29645], [0, 0, -7391, 31923]] },
    // z084_2 pinch base left
    HandFit { centre: [-0.0466891, 0.0018386, 0.0199765], offset: [0.04775254, 0.05397045, 0.03407516], axes: [3, 2, 1], mirror: 1,
        joints: [[4850, -4211, -495, 32128], [0, 0, -2224, 32691], [0, 0, -2349, 32683], [205, 130, -5633, 32278], [0, 0, -13033, 30063], [0, 0, -6643, 32086], [982, 924, -10447, 31028], [0, 0, -15364, 28941], [0, 0, -7971, 31783], [750, 522, -11474, 30679], [0, 0, -16073, 28554], [0, 0, -8428, 31665], [462, 294, -11858, 30541], [0, 0, -16478, 28322], [0, 0, -8679, 31597]] },
    // z084_2 pinch base right
    HandFit { centre: [-0.0466891, 0.0018386, 0.0199765], offset: [0.04753283, 0.05473106, 0.03374902], axes: [3, 2, 1], mirror: 1,
        joints: [[4888, -4018, -306, 32149], [0, 0, -2162, 32696], [0, 0, -2247, 32690], [196, 133, -6235, 32167], [0, 0, -13350, 29924], [0, 0, -6768, 32060], [977, 929, -10626, 30967], [0, 0, -15448, 28897], [0, 0, -8007, 31774], [749, 523, -11536, 30656], [0, 0, -16101, 28538], [0, 0, -8441, 31661], [462, 294, -11884, 30531], [0, 0, -16490, 28316], [0, 0, -8685, 31595]] },
    // z086_1 pinch base left
    HandFit { centre: [-0.0228428, 0.0000000, 0.0076200], offset: [0.04974824, 0.03528635, 0.00789657], axes: [-2, 3, 1], mirror: 1,
        joints: [[3870, -1378, -1554, 32471], [0, 0, -3590, 32570], [0, 0, -5259, 32342], [-146, -471, -6206, 32170], [0, 0, -10953, 30882], [0, 0, -5546, 32294], [-1417, -1131, -8134, 31690], [0, 0, -10009, 31201], [0, 0, -5823, 32245], [665, 87, -16517, 28292], [0, 0, -19819, 26093], [0, 0, -10365, 31085], [-1502, -285, -12182, 30380], [0, 0, -19021, 26681], [0, 0, -10007, 31202]] },
    // z086_1 pinch base right
    HandFit { centre: [-0.0228428, 0.0000000, 0.0076200], offset: [0.04993124, 0.03677621, 0.00923749], axes: [-2, 3, 1], mirror: 1,
        joints: [[3873, -1227, -1368, 32485], [0, 0, -3502, 32579], [0, 0, -5264, 32341], [-76, -243, -5900, 32231], [0, 0, -10882, 30907], [0, 0, -5758, 32257], [-948, -707, -8241, 31692], [0, 0, -9538, 31348], [0, 0, -4968, 32388], [710, 122, -16614, 28233], [0, 0, -19784, 26120], [0, 0, -10389, 31076], [-1502, -285, -12182, 30380], [0, 0, -19021, 26681], [0, 0, -10007, 31202]] },
    // z086_2 pinch base left
    HandFit { centre: [-0.0468428, 0.0000000, 0.0076200], offset: [0.05442157, 0.05928937, 0.01661056], axes: [-2, 3, 1], mirror: 1,
        joints: [[4403, -5254, -1508, 32006], [0, 0, -3139, 32616], [0, 0, -3092, 32621], [247, 228, -5199, 32350], [0, 0, -13787, 29725], [0, 0, -7173, 31972], [-81, -39, -13469, 29871], [0, 0, -20528, 25540], [0, 0, -10472, 31049], [-28, -2, -13648, 29789], [0, 0, -18544, 27015], [0, 0, -9723, 31291], [27, 13, -13561, 29829], [0, 0, -17727, 27558], [0, 0, -9247, 31435]] },
    // z086_2 pinch base right
    HandFit { centre: [-0.0468428, 0.0000000, 0.0076200], offset: [0.05422259, 0.05910348, 0.01652674], axes: [-2, 3, 1], mirror: 1,
        joints: [[4435, -5177, -1553, 32012], [0, 0, -3172, 32613], [0, 0, -3146, 32616], [247, 226, -5223, 32346], [0, 0, -13769, 29734], [0, 0, -7162, 31975], [-81, -39, -13471, 29870], [0, 0, -20538, 25532], [0, 0, -10475, 31047], [-39, -14, -13669, 29780], [0, 0, -18592, 26982], [0, 0, -9752, 31282], [27, 13, -13561, 29829], [0, 0, -17727, 27558], [0, 0, -9247, 31435]] },
    // z090_1 palm base left
    HandFit { centre: [-0.0236885, 0.0002527, 0.0017402], offset: [0.01873442, 0.02589944, 0.00311477], axes: [2, -3, 1], mirror: 1,
        joints: [[2761, -3161, -1865, 32444], [0, 0, -5926, 32227], [0, 0, -1400, 32737], [87, -462, -2423, 32674], [0, 0, -5485, 32305], [0, 0, -2569, 32666], [36, 133, -2436, 32676], [0, 0, -5571, 32290], [0, 0, -2626, 32662], [-12, 267, -2062, 32701], [0, 0, -5342, 32329], [0, 0, -2583, 32665], [-120, 678, -2107, 32692], [0, 0, -5394, 32320], [0, 0, -2666, 32658]] },
    // z090_1 palm base right
    HandFit { centre: [-0.0236885, 0.0002527, 0.0017402], offset: [0.02070832, 0.02948755, 0.00121221], axes: [2, -3, 1], mirror: 1,
        joints: [[3217, -3072, -1718, 32418], [0, 0, -5576, 32289], [0, 0, -1573, 32729], [87, -462, -2423, 32674], [0, 0, -5485, 32305], [0, 0, -2569, 32666], [36, 133, -2436, 32676], [0, 0, -5571, 32290], [0, 0, -2626, 32662], [-12, 267, -2062, 32701], [0, 0, -5342, 32329], [0, 0, -2583, 32665], [-120, 678, -2107, 32692], [0, 0, -5394, 32320], [0, 0, -2666, 32658]] },
    // z090_2 palm base left
    HandFit { centre: [-0.0496885, -0.0037535, 0.0017402], offset: [0.01108647, 0.02460965, 0.01277307], axes: [2, -3, 1], mirror: 1,
        joints: [[2286, -3336, -1515, 32481], [0, 0, -4775, 32417], [0, 0, -1677, 32724], [10, -751, -3530, 32568], [0, 0, -7088, 31991], [0, 0, -3260, 32604], [94, 225, -3693, 32557], [0, 0, -7131, 31982], [0, 0, -3270, 32603], [-2, 289, -3229, 32606], [0, 0, -6642, 32087], [0, 0, -3111, 32619], [-124, 714, -3064, 32615], [0, 0, -6416, 32133], [0, 0, -3074, 32622]] },
    // z090_2 palm base right
    HandFit { centre: [-0.0496885, -0.0037535, 0.0017402], offset: [0.01959299, 0.03137459, 0.00561370], axes: [2, -3, 1], mirror: 1,
        joints: [[3004, -1963, -2228, 32494], [0, 0, -4854, 32406], [0, 0, -1677, 32724], [10, -751, -3530, 32568], [0, 0, -7088, 31991], [0, 0, -3260, 32604], [94, 225, -3693, 32557], [0, 0, -7131, 31982], [0, 0, -3270, 32603], [-2, 289, -3229, 32606], [0, 0, -6642, 32087], [0, 0, -3111, 32619], [-124, 714, -3064, 32615], [0, 0, -6416, 32133], [0, 0, -3074, 32622]] },
    // z093_1 bar base left
    HandFit { centre: [-0.0331975, -0.0000019, 0.0224577], offset: [0.04197010, 0.04762031, 0.01980155], axes: [3, 2, 1], mirror: 1,
        joints: [[-92, -6892, -2173, 31960], [0, 0, -13660, 29784], [0, 0, -8952, 31520], [161, 119, -6075, 32198], [0, 0, -13031, 30064], [0, 0, -6957, 32020], [36, 24, -7222, 31961], [0, 0, -13834, 29704], [0, 0, -7324, 31938], [434, 538, -6810, 32044], [0, 0, -13540, 29839], [0, 0, -7329, 31937], [248, 205, -8443, 31659], [0, 0, -14574, 29348], [0, 0, -7756, 31836]] },
    // z093_1 bar base right
    HandFit { centre: [-0.0331975, -0.0000019, 0.0224577], offset: [0.04162882, 0.04733315, 0.01981702], axes: [3, 2, 1], mirror: 1,
        joints: [[-115, -6916, -2154, 31956], [0, 0, -13646, 29790], [0, 0, -8948, 31522], [153, 105, -6288, 32158], [0, 0, -13031, 30064], [0, 0, -6954, 32021], [33, 18, -7190, 31968], [0, 0, -13766, 29735], [0, 0, -7310, 31941], [437, 541, -6762, 32054], [0, 0, -13510, 29852], [0, 0, -7318, 31939], [247, 204, -8408, 31668], [0, 0, -14582, 29343], [0, 0, -7761, 31835]] },
    // z093_2 bar base left
    HandFit { centre: [-0.0599715, 0.0000930, 0.0220151], offset: [0.04489188, 0.03515699, -0.00870984], axes: [3, 2, 1], mirror: 1,
        joints: [[-4150, -7211, -3096, 31542], [0, 0, -13415, 29895], [0, 0, -9349, 31405], [16, 11, -8799, 31563], [0, 0, -14609, 29330], [0, 0, -7610, 31871], [4, 1, -9412, 31386], [0, 0, -15352, 28948], [0, 0, -8028, 31768], [496, 407, -8133, 31735], [0, 0, -14719, 29275], [0, 0, -7859, 31811], [69, 67, -9333, 31410], [0, 0, -15731, 28744], [0, 0, -8327, 31691]] },
    // z093_2 bar base right
    HandFit { centre: [-0.0599715, 0.0000930, 0.0220151], offset: [0.04509800, 0.03544034, -0.00881406], axes: [3, 2, 1], mirror: 1,
        joints: [[-4200, -7164, -2995, 31555], [0, 0, -13454, 29878], [0, 0, -9386, 31394], [18, 13, -8849, 31549], [0, 0, -14708, 29281], [0, 0, -7659, 31859], [6, 3, -9361, 31401], [0, 0, -15341, 28954], [0, 0, -8021, 31770], [507, 413, -8042, 31758], [0, 0, -14651, 29309], [0, 0, -7824, 31819], [42, 51, -9305, 31418], [0, 0, -15707, 28757], [0, 0, -8310, 31696]] },
    // z094_1 bar base left
    HandFit { centre: [-0.0329891, -0.0000019, 0.0224577], offset: [0.04160200, 0.04755504, 0.01769773], axes: [3, 2, 1], mirror: 1,
        joints: [[-300, -6684, -2155, 32004], [0, 0, -13730, 29752], [0, 0, -9257, 31432], [176, 126, -6001, 32212], [0, 0, -13141, 30016], [0, 0, -7042, 32001], [-11, -13, -7068, 31996], [0, 0, -13926, 29660], [0, 0, -7414, 31917], [681, 654, -6425, 32117], [0, 0, -13390, 29906], [0, 0, -7268, 31951], [213, 192, -8012, 31771], [0, 0, -14353, 29456], [0, 0, -7647, 31862]] },
    // z094_1 bar base right
    HandFit { centre: [-0.0329891, -0.0000019, 0.0224577], offset: [0.04165292, 0.04761389, 0.01781945], axes: [3, 2, 1], mirror: 1,
        joints: [[-301, -6678, -2176, 32004], [0, 0, -13686, 29772], [0, 0, -9230, 31440], [176, 127, -6006, 32211], [0, 0, -13192, 29994], [0, 0, -7060, 31997], [1, 1, -7030, 32004], [0, 0, -13884, 29680], [0, 0, -7391, 31923], [690, 665, -6396, 32122], [0, 0, -13377, 29912], [0, 0, -7264, 31952], [205, 186, -8132, 31741], [0, 0, -14464, 29402], [0, 0, -7701, 31849]] },
    // z094_2 bar base left
    HandFit { centre: [-0.0599851, 0.0000930, 0.0220151], offset: [0.04538924, 0.03469927, -0.00843402], axes: [3, 2, 1], mirror: 1,
        joints: [[-3122, -8122, -2886, 31459], [0, 0, -13343, 29927], [0, 0, -9069, 31487], [78, 20, -8724, 31584], [0, 0, -14791, 29239], [0, 0, -7753, 31836], [12, 6, -9412, 31386], [0, 0, -15466, 28887], [0, 0, -8129, 31743], [436, 371, -8184, 31723], [0, 0, -14778, 29245], [0, 0, -7992, 31777], [57, 21, -9433, 31380], [0, 0, -15793, 28710], [0, 0, -8369, 31680]] },
    // z094_2 bar base right
    HandFit { centre: [-0.0599851, 0.0000930, 0.0220151], offset: [0.04524795, 0.03507089, -0.00847972], axes: [3, 2, 1], mirror: 1,
        joints: [[-3168, -8374, -2883, 31388], [0, 0, -13524, 29846], [0, 0, -9050, 31492], [77, 19, -8814, 31559], [0, 0, -14842, 29213], [0, 0, -7784, 31829], [11, 5, -9384, 31395], [0, 0, -15400, 28922], [0, 0, -8112, 31747], [442, 376, -8121, 31740], [0, 0, -14652, 29309], [0, 0, -7945, 31789], [72, 28, -9482, 31365], [0, 0, -15764, 28726], [0, 0, -8354, 31684]] },
    // z095_1 bar base left
    HandFit { centre: [-0.0331975, -0.0000019, 0.0214577], offset: [0.04080757, 0.04767946, 0.02043687], axes: [3, 2, 1], mirror: 1,
        joints: [[123, -6986, -2170, 31940], [0, 0, -13722, 29756], [0, 0, -8817, 31559], [167, 115, -5977, 32217], [0, 0, -13158, 30009], [0, 0, -7035, 32003], [1, 1, -7119, 31984], [0, 0, -14009, 29621], [0, 0, -7479, 31902], [464, 519, -6697, 32068], [0, 0, -13785, 29726], [0, 0, -7505, 31896], [312, 236, -8380, 31675], [0, 0, -14841, 29213], [0, 0, -7933, 31792]] },
    // z095_1 bar base right
    HandFit { centre: [-0.0331975, -0.0000019, 0.0214577], offset: [0.04083891, 0.04774058, 0.02053831], axes: [3, 2, 1], mirror: 1,
        joints: [[130, -6962, -2180, 31944], [0, 0, -13691, 29770], [0, 0, -8809, 31561], [166, 118, -6072, 32199], [0, 0, -13245, 29971], [0, 0, -7073, 31994], [-2, -2, -7088, 31991], [0, 0, -13998, 29627], [0, 0, -7478, 31902], [466, 522, -6675, 32072], [0, 0, -13789, 29724], [0, 0, -7509, 31895], [319, 241, -8426, 31663], [0, 0, -14876, 29195], [0, 0, -7948, 31789]] },
    // z095_2 bar base left
    HandFit { centre: [-0.0601975, 0.0000930, 0.0210151], offset: [0.04307057, 0.03819841, -0.00867875], axes: [3, 2, 1], mirror: 1,
        joints: [[-1966, -8112, -2926, 31551], [0, 0, -13739, 29748], [0, 0, -9075, 31485], [77, 78, -8005, 31774], [0, 0, -14479, 29394], [0, 0, -7625, 31868], [2, 1, -8883, 31540], [0, 0, -15076, 29093], [0, 0, -7934, 31792], [451, 484, -7815, 31815], [0, 0, -14369, 29448], [0, 0, -7698, 31850], [107, 88, -9266, 31429], [0, 0, -15512, 28863], [0, 0, -8230, 31717]] },
    // z095_2 bar base right
    HandFit { centre: [-0.0601975, 0.0000930, 0.0210151], offset: [0.04340397, 0.03838033, -0.00876234], axes: [3, 2, 1], mirror: 1,
        joints: [[-1982, -8154, -2906, 31541], [0, 0, -13757, 29739], [0, 0, -9082, 31483], [74, 75, -8049, 31763], [0, 0, -14607, 29331], [0, 0, -7689, 31852], [1, 0, -8842, 31551], [0, 0, -15064, 29099], [0, 0, -7931, 31793], [466, 496, -7728, 31835], [0, 0, -14316, 29474], [0, 0, -7676, 31855], [73, 66, -9245, 31436], [0, 0, -15538, 28848], [0, 0, -8242, 31714]] },
    // z096_1 bar base left
    HandFit { centre: [-0.0331975, -0.0000019, 0.0214665], offset: [0.04085587, 0.04772939, 0.02022695], axes: [3, 2, 1], mirror: 1,
        joints: [[119, -6983, -2183, 31940], [0, 0, -13711, 29760], [0, 0, -8879, 31541], [178, 135, -5895, 32232], [0, 0, -13219, 29982], [0, 0, -7129, 31982], [7, 5, -7130, 31982], [0, 0, -13941, 29653], [0, 0, -7441, 31911], [504, 538, -6858, 32033], [0, 0, -13540, 29838], [0, 0, -7358, 31930], [282, 254, -8411, 31667], [0, 0, -14657, 29306], [0, 0, -7845, 31814]] },
    // z096_1 bar base right
    HandFit { centre: [-0.0331975, -0.0000019, 0.0214665], offset: [0.04067350, 0.04768196, 0.02016396], axes: [3, 2, 1], mirror: 1,
        joints: [[128, -6924, -2176, 31953], [0, 0, -13683, 29774], [0, 0, -8874, 31542], [174, 132, -6049, 32203], [0, 0, -13285, 29953], [0, 0, -7153, 31977], [3, 1, -7103, 31988], [0, 0, -13893, 29676], [0, 0, -7421, 31916], [508, 542, -6849, 32035], [0, 0, -13509, 29852], [0, 0, -7344, 31933], [281, 253, -8421, 31664], [0, 0, -14631, 29319], [0, 0, -7830, 31818]] },
    // z096_2 bar base left
    HandFit { centre: [-0.0601975, 0.0000930, 0.0210151], offset: [0.04332549, 0.03571855, -0.00891998], axes: [3, 2, 1], mirror: 1,
        joints: [[-3404, -7564, -2795, 31576], [0, 0, -13827, 29707], [0, 0, -7843, 31814], [75, 51, -8428, 31664], [0, 0, -14870, 29199], [0, 0, -7822, 31820], [1, 1, -9171, 31457], [0, 0, -15467, 28887], [0, 0, -8128, 31743], [758, 552, -8092, 31738], [0, 0, -14819, 29225], [0, 0, -7922, 31795], [141, 125, -9239, 31437], [0, 0, -15844, 28682], [0, 0, -8423, 31666]] },
    // z096_2 bar base right
    HandFit { centre: [-0.0601975, 0.0000930, 0.0210151], offset: [0.04361457, 0.03548338, -0.00949068], axes: [3, 2, 1], mirror: 1,
        joints: [[-3441, -7454, -2685, 31608], [0, 0, -13809, 29715], [0, 0, -7875, 31807], [64, 43, -8564, 31628], [0, 0, -14997, 29134], [0, 0, -7877, 31806], [2, 1, -9209, 31446], [0, 0, -15518, 28860], [0, 0, -8146, 31738], [768, 559, -8012, 31758], [0, 0, -14758, 29255], [0, 0, -7898, 31801], [79, 85, -9134, 31468], [0, 0, -15745, 28736], [0, 0, -8370, 31680]] },
    // z101_1 tray base left
    HandFit { centre: [0.0296103, -0.0000194, 0.0035280], offset: [0.02091878, 0.03950979, -0.01760976], axes: [3, 2, 1], mirror: 0,
        joints: [[2893, -5140, 2504, 32134], [0, 0, -3491, 32581], [0, 0, -1790, 32718], [330, -83, -9216, 31442], [0, 0, -6240, 32167], [0, 0, -2884, 32640], [-56, -275, -7334, 31934], [0, 0, -6536, 32109], [0, 0, -2953, 32634], [-46, 174, -3892, 32535], [0, 0, -5834, 32243], [0, 0, -2784, 32648], [-34, 817, -1902, 32701], [0, 0, -5070, 32372], [0, 0, -2524, 32670]] },
    // z101_1 tray base right
    HandFit { centre: [0.0296103, -0.0000194, 0.0035280], offset: [0.02635147, 0.03822215, -0.02184224], axes: [3, 2, 1], mirror: 0,
        joints: [[3477, -3016, 3356, 32268], [0, 0, -3748, 32552], [0, 0, -1790, 32718], [238, -230, -4533, 32450], [0, 0, -6398, 32136], [0, 0, -2942, 32635], [-118, -350, -5492, 32301], [0, 0, -6853, 32042], [0, 0, -3061, 32624], [-3, 273, -5246, 32343], [0, 0, -6730, 32068], [0, 0, -3058, 32624], [-59, 938, -3736, 32540], [0, 0, -6144, 32186], [0, 0, -2958, 32633]] },
    // z101_2 tray base left
    HandFit { centre: [0.0572604, -0.0000194, 0.0035280], offset: [0.02704331, 0.04047489, -0.00562862], axes: [3, 2, 1], mirror: 0,
        joints: [[3800, -3857, 1731, 32270], [0, 0, -4003, 32522], [0, 0, -1808, 32717], [436, 574, -6022, 32201], [0, 0, -6944, 32023], [0, 0, -3164, 32614], [63, 145, -5238, 32345], [0, 0, -6807, 32052], [0, 0, -3119, 32618], [-5, 317, -3871, 32536], [0, 0, -6217, 32172], [0, 0, -2922, 32636], [-231, 492, -3615, 32562], [0, 0, -6182, 32179], [0, 0, -2982, 32631]] },
    // z101_2 tray base right
    HandFit { centre: [0.0572604, -0.0000194, 0.0035280], offset: [0.02268578, 0.03707266, -0.00254395], axes: [3, 2, 1], mirror: 0,
        joints: [[3536, -4457, 1550, 32232], [0, 0, -4003, 32522], [0, 0, -1808, 32717], [680, 620, -5679, 32258], [0, 0, -7161, 31975], [0, 0, -3212, 32609], [139, 27, -4423, 32467], [0, 0, -6789, 32056], [0, 0, -3089, 32621], [-10, 306, -4509, 32454], [0, 0, -6478, 32120], [0, 0, -2987, 32631], [-234, 491, -3830, 32538], [0, 0, -6285, 32159], [0, 0, -3022, 32627]] },
    // z133_1 pack base left
    HandFit { centre: [-0.0667878, -0.0003700, -0.0556500], offset: [0.02777575, 0.03509796, -0.00971014], axes: [2, 1, 3], mirror: 1,
        joints: [[6842, -7453, -4854, 30786], [0, 0, -12123, 30442], [0, 0, -3466, 32583], [159, 166, 89, 32766], [0, 0, -6579, 32100], [0, 0, -3581, 32571], [-1, -9, -608, 32761], [0, 0, -6752, 32064], [0, 0, -3695, 32558], [-95, -175, -587, 32761], [0, 0, -6762, 32062], [0, 0, -3761, 32550], [-173, -485, -3102, 32616], [0, 0, -8105, 31749], [0, 0, -4372, 32474]] },
    // z133_1 pack base right
    HandFit { centre: [-0.0667878, -0.0003700, -0.0556500], offset: [0.02757488, 0.03062790, -0.01046729], axes: [2, 1, 3], mirror: 1,
        joints: [[6957, -7247, -4945, 30795], [0, 0, -12042, 30474], [0, 0, -3443, 32586], [158, 173, 250, 32765], [0, 0, -6508, 32114], [0, 0, -3556, 32573], [-6, -9, -470, 32764], [0, 0, -6671, 32081], [0, 0, -3663, 32562], [-100, -179, -335, 32765], [0, 0, -6573, 32101], [0, 0, -3684, 32559], [-212, -602, -3198, 32604], [0, 0, -7996, 31776], [0, 0, -4328, 32480]] },
    // z133_2 pack base left
    HandFit { centre: [-0.0667878, -0.0003700, -0.0556500], offset: [0.02778896, 0.03514221, -0.01011251], axes: [2, 1, 3], mirror: 1,
        joints: [[6835, -7455, -4844, 30788], [0, 0, -12138, 30436], [0, 0, -3454, 32584], [152, 163, 14, 32766], [0, 0, -6610, 32093], [0, 0, -3594, 32569], [-10, -35, -606, 32761], [0, 0, -6748, 32065], [0, 0, -3689, 32559], [-123, -331, -842, 32754], [0, 0, -6834, 32047], [0, 0, -3789, 32547], [-157, -442, -3040, 32622], [0, 0, -8054, 31762], [0, 0, -4353, 32477]] },
    // z133_2 pack base right
    HandFit { centre: [-0.0667878, -0.0003700, -0.0556500], offset: [0.02802782, 0.03047072, -0.01050544], axes: [2, 1, 3], mirror: 1,
        joints: [[7522, -6576, -5406, 30735], [0, 0, -12601, 30247], [0, 0, -3906, 32533], [164, 176, 163, 32766], [0, 0, -6529, 32110], [0, 0, -3559, 32573], [-2, -13, -549, 32762], [0, 0, -6685, 32078], [0, 0, -3672, 32561], [-98, -182, -419, 32764], [0, 0, -6599, 32096], [0, 0, -3696, 32558], [-250, -646, -3237, 32599], [0, 0, -8020, 31770], [0, 0, -4341, 32478]] },
    // z134_1 pack base left
    HandFit { centre: [-0.0667878, -0.0003700, -0.0561900], offset: [0.02780803, 0.03515879, -0.00814074], axes: [2, 1, 3], mirror: 1,
        joints: [[6807, -7420, -4928, 30790], [0, 0, -12089, 30455], [0, 0, -3363, 32594], [158, 167, 86, 32766], [0, 0, -6552, 32105], [0, 0, -3569, 32572], [-1, -9, -615, 32761], [0, 0, -6734, 32068], [0, 0, -3686, 32559], [-74, -159, -552, 32762], [0, 0, -6728, 32069], [0, 0, -3752, 32552], [-134, -399, -2890, 32637], [0, 0, -8013, 31772], [0, 0, -4342, 32478]] },
    // z134_1 pack base right
    HandFit { centre: [-0.0667878, -0.0003700, -0.0561900], offset: [0.02751956, 0.03002491, -0.00947261], axes: [2, 1, 3], mirror: 1,
        joints: [[6893, -7259, -5011, 30795], [0, 0, -12055, 30469], [0, 0, -3332, 32597], [170, 213, 249, 32765], [0, 0, -6470, 32122], [0, 0, -3527, 32577], [-5, -5, -483, 32763], [0, 0, -6670, 32081], [0, 0, -3660, 32562], [-89, -169, -350, 32765], [0, 0, -6584, 32099], [0, 0, -3690, 32559], [-249, -647, -3159, 32607], [0, 0, -7965, 31784], [0, 0, -4310, 32482]] },
    // z134_2 pack base left
    HandFit { centre: [-0.0667878, -0.0003700, -0.0561900], offset: [0.02794102, 0.03514696, -0.00858458], axes: [2, 1, 3], mirror: 1,
        joints: [[6752, -7415, -4849, 30816], [0, 0, -12112, 30446], [0, 0, -3351, 32595], [157, 166, -9, 32766], [0, 0, -6577, 32100], [0, 0, -3579, 32571], [3, -11, -645, 32761], [0, 0, -6715, 32072], [0, 0, -3678, 32560], [-120, -352, -989, 32750], [0, 0, -6841, 32045], [0, 0, -3791, 32547], [-123, -363, -2857, 32640], [0, 0, -7946, 31789], [0, 0, -4313, 32482]] },
    // z134_2 pack base right
    HandFit { centre: [-0.0667878, -0.0003700, -0.0561900], offset: [0.02854923, 0.03024427, -0.00960910], axes: [2, 1, 3], mirror: 1,
        joints: [[7392, -6423, -5328, 30812], [0, 0, -12225, 30401], [0, 0, -3993, 32523], [163, 183, 125, 32766], [0, 0, -6650, 32085], [0, 0, -3607, 32568], [-2, -16, -612, 32761], [0, 0, -6772, 32060], [0, 0, -3701, 32557], [-87, -183, -522, 32762], [0, 0, -6681, 32079], [0, 0, -3725, 32555], [-235, -656, -3523, 32570], [0, 0, -8058, 31761], [0, 0, -4339, 32478]] },
    // z135_1 bar base left
    HandFit { centre: [-0.0425000, 0.0000000, 0.0210000], offset: [0.01943790, 0.02506152, 0.01925079], axes: [3, 1, -2], mirror: 2,
        joints: [[5790, -5301, -11935, 29489], [0, 0, -13763, 29736], [0, 0, -15264, 28995], [6688, 524, -20246, 24875], [0, 0, -19041, 26667], [0, 0, -8836, 31553], [6254, -357, -17249, 27146], [0, 0, -22569, 23755], [0, 0, -12465, 30303], [4379, 976, -9860, 30925], [0, 0, -24619, 21623], [0, 0, -13251, 29968], [2330, -220, -7374, 31841], [0, 0, -24964, 21225], [0, 0, -12951, 30099]] },
    // z135_1 bar base right
    HandFit { centre: [-0.0425000, 0.0000000, 0.0210000], offset: [0.01903383, 0.02564172, 0.01967212], axes: [3, 1, -2], mirror: 2,
        joints: [[6009, -5507, -12519, 29164], [0, 0, -13594, 29814], [0, 0, -14908, 29179], [6331, 528, -20588, 24687], [0, 0, -19278, 26496], [0, 0, -8914, 31531], [6292, -301, -17132, 27212], [0, 0, -22706, 23624], [0, 0, -12562, 30263], [4343, 855, -9858, 30934], [0, 0, -24671, 21565], [0, 0, -13318, 29939], [2405, -228, -7396, 31830], [0, 0, -24959, 21230], [0, 0, -12917, 30114]] },
    // z135_2 bar base left
    HandFit { centre: [-0.0425000, 0.0000000, 0.0210000], offset: [0.01964496, 0.02670281, 0.02039436], axes: [3, 1, -2], mirror: 2,
        joints: [[2278, -1632, -12932, 29977], [0, 0, -13653, 29787], [0, 0, -14854, 29207], [6664, 1180, -22659, 22681], [0, 0, -16147, 28512], [0, 0, -10496, 31040], [6260, -15, -19243, 25772], [0, 0, -22383, 23931], [0, 0, -12378, 30339], [4102, 1587, -10885, 30592], [0, 0, -24196, 22096], [0, 0, -12920, 30112], [203, 522, -6766, 32056], [0, 0, -25318, 20801], [0, 0, -12049, 30471]] },
    // z135_2 bar base right
    HandFit { centre: [-0.0425000, 0.0000000, 0.0210000], offset: [0.01817376, 0.02496875, 0.01974463], axes: [3, 1, -2], mirror: 2,
        joints: [[2363, -2253, -13398, 29724], [0, 0, -13959, 29645], [0, 0, -15633, 28797], [6997, 1154, -22361, 22878], [0, 0, -16978, 28026], [0, 0, -10926, 30892], [6246, 34, -19040, 25926], [0, 0, -22599, 23727], [0, 0, -12589, 30252], [3717, 1438, -11048, 30590], [0, 0, -24630, 21611], [0, 0, -13208, 29987], [375, 518, -7263, 31946], [0, 0, -25352, 20759], [0, 0, -12023, 30481]] },
    // z140_1 bar base left
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.04305660, 0.03100983, 0.00003687], axes: [3, 2, 1], mirror: 1,
        joints: [[-4708, -7496, -718, 31540], [0, 0, -14667, 29301], [0, 0, -12168, 30424], [122, -109, -10316, 31100], [0, 0, -16664, 28213], [0, 0, -8661, 31602], [-430, -244, -10246, 31120], [0, 0, -17585, 27649], [0, 0, -9209, 31446], [-975, -431, -8141, 31722], [0, 0, -17647, 27609], [0, 0, -9499, 31360], [-1008, -207, -11207, 30774], [0, 0, -21452, 24769], [0, 0, -11804, 30567]] },
    // z140_1 bar base right
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.04299585, 0.03119921, 0.00089772], axes: [3, 2, 1], mirror: 1,
        joints: [[-4561, -7081, -605, 31660], [0, 0, -14168, 29546], [0, 0, -12165, 30425], [127, -107, -10459, 31052], [0, 0, -16754, 28160], [0, 0, -8692, 31593], [-443, -250, -10288, 31106], [0, 0, -17594, 27643], [0, 0, -9198, 31450], [-990, -435, -8091, 31734], [0, 0, -17520, 27690], [0, 0, -9437, 31379], [-1023, -211, -11233, 30764], [0, 0, -21585, 24653], [0, 0, -11849, 30550]] },
    // z140_2 pinch base left
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.05719639, 0.05570389, 0.03241044], axes: [3, 2, 1], mirror: 1,
        joints: [[5046, -3328, -938, 32191], [0, 0, -2308, 32686], [0, 0, -2121, 32698], [160, 105, -5658, 32274], [0, 0, -14845, 29211], [0, 0, -7558, 31883], [1161, 327, -13661, 29759], [0, 0, -21294, 24905], [0, 0, -10896, 30902], [628, 463, -13004, 30066], [0, 0, -19333, 26456], [0, 0, -9988, 31208], [40, 53, -13103, 30033], [0, 0, -18132, 27293], [0, 0, -9445, 31376]] },
    // z140_2 pinch base right
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.05720466, 0.05504203, 0.03238552], axes: [3, 2, 1], mirror: 1,
        joints: [[5039, -3334, -907, 32192], [0, 0, -2234, 32691], [0, 0, -2111, 32699], [157, 103, -5761, 32256], [0, 0, -14941, 29162], [0, 0, -7607, 31872], [1135, 366, -13676, 29753], [0, 0, -21341, 24865], [0, 0, -10912, 30897], [586, 457, -12975, 30080], [0, 0, -19370, 26429], [0, 0, -10009, 31201], [40, 53, -13095, 30036], [0, 0, -18150, 27281], [0, 0, -9454, 31373]] },
    // z141_1 bar base left
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.04368177, 0.02999786, -0.00007566], axes: [3, 2, 1], mirror: 1,
        joints: [[-3575, -8279, -536, 31497], [0, 0, -14673, 29298], [0, 0, -12257, 30388], [104, 17, -9782, 31273], [0, 0, -17468, 27722], [0, 0, -9227, 31441], [36, -76, -10305, 31104], [0, 0, -17812, 27503], [0, 0, -9161, 31460], [-861, -391, -8387, 31661], [0, 0, -17674, 27592], [0, 0, -9503, 31359], [-950, -201, -11166, 30791], [0, 0, -21263, 24931], [0, 0, -11691, 30610]] },
    // z141_1 bar base right
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.04311570, 0.03009044, -0.00087512], axes: [3, 2, 1], mirror: 1,
        joints: [[-3977, -8076, 431, 31503], [0, 0, -13895, 29675], [0, 0, -12288, 30376], [122, 25, -9852, 31251], [0, 0, -17599, 27640], [0, 0, -9291, 31422], [8, -61, -10348, 31090], [0, 0, -17735, 27553], [0, 0, -9288, 31423], [-953, -440, -8249, 31694], [0, 0, -17593, 27643], [0, 0, -9464, 31370], [-975, -206, -11190, 30781], [0, 0, -21453, 24768], [0, 0, -11780, 30576]] },
    // z141_2 pinch base left
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.05776479, 0.05740695, 0.03190423], axes: [3, 2, 1], mirror: 1,
        joints: [[4835, -4043, -1297, 32129], [0, 0, -2615, 32662], [0, 0, -2109, 32699], [167, 111, -5674, 32271], [0, 0, -14335, 29465], [0, 0, -7243, 31956], [1095, 742, -14400, 29404], [0, 0, -20898, 25238], [0, 0, -10296, 31107], [472, 284, -12486, 30290], [0, 0, -18754, 26870], [0, 0, -9667, 31309], [-8, 34, -12956, 30097], [0, 0, -17854, 27476], [0, 0, -9297, 31421]] },
    // z141_2 pinch base right
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.05814231, 0.05660483, 0.03210687], axes: [3, 2, 1], mirror: 1,
        joints: [[4807, -4066, -1208, 32134], [0, 0, -2516, 32670], [0, 0, -2091, 32700], [163, 108, -5795, 32250], [0, 0, -14480, 29394], [0, 0, -7307, 31942], [1000, 750, -14196, 29506], [0, 0, -20981, 25169], [0, 0, -10292, 31109], [570, 315, -12505, 30280], [0, 0, -18781, 26851], [0, 0, -9672, 31307], [-8, 34, -12957, 30096], [0, 0, -17860, 27472], [0, 0, -9298, 31420]] },
    // z142_1 bar base left
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.04323235, 0.03073058, -0.00099245], axes: [3, 2, 1], mirror: 1,
        joints: [[-3782, -7999, -709, 31542], [0, 0, -14775, 29247], [0, 0, -12162, 30426], [-117, -49, -9550, 31344], [0, 0, -17580, 27652], [0, 0, -9291, 31422], [66, 34, -9682, 31304], [0, 0, -18178, 27262], [0, 0, -9667, 31309], [-892, -371, -7826, 31804], [0, 0, -18176, 27264], [0, 0, -9861, 31248], [-978, -224, -10798, 30920], [0, 0, -21471, 24752], [0, 0, -11817, 30562]] },
    // z142_1 bar base right
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.04299841, 0.03051731, -0.00094602], axes: [3, 2, 1], mirror: 1,
        joints: [[-4121, -7868, 184, 31540], [0, 0, -13822, 29709], [0, 0, -12179, 30419], [-99, -39, -9637, 31318], [0, 0, -17655, 27604], [0, 0, -9318, 31414], [68, 35, -9731, 31289], [0, 0, -18235, 27224], [0, 0, -9689, 31302], [-901, -369, -7683, 31839], [0, 0, -18104, 27311], [0, 0, -9827, 31259], [-986, -224, -10756, 30935], [0, 0, -21563, 24672], [0, 0, -11848, 30550]] },
    // z142_2 pinch base left
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.05728551, 0.05456400, 0.03234277], axes: [3, 2, 1], mirror: 1,
        joints: [[5037, -3325, -855, 32195], [0, 0, -2192, 32694], [0, 0, -2104, 32699], [150, 98, -5807, 32248], [0, 0, -15031, 29116], [0, 0, -7658, 31860], [1172, 243, -13689, 29747], [0, 0, -21359, 24849], [0, 0, -10998, 30866], [640, 472, -13050, 30046], [0, 0, -19377, 26424], [0, 0, -10022, 31197], [40, 53, -13147, 30014], [0, 0, -18176, 27264], [0, 0, -9470, 31369]] },
    // z142_2 pinch base right
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.05718010, 0.05510049, 0.03237779], axes: [3, 2, 1], mirror: 1,
        joints: [[5032, -3339, -869, 32194], [0, 0, -2209, 32692], [0, 0, -2107, 32699], [157, 103, -5755, 32257], [0, 0, -14936, 29165], [0, 0, -7605, 31872], [1138, 368, -13699, 29742], [0, 0, -21328, 24875], [0, 0, -10907, 30899], [586, 457, -12975, 30080], [0, 0, -19370, 26429], [0, 0, -10009, 31201], [40, 53, -13095, 30036], [0, 0, -18150, 27281], [0, 0, -9454, 31373]] },
    // z143_1 bar base left
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.04331499, 0.03013201, 0.00184647], axes: [3, 2, 1], mirror: 1,
        joints: [[-3835, -8044, 124, 31532], [0, 0, -13761, 29737], [0, 0, -12033, 30478], [115, -160, -10481, 31045], [0, 0, -16703, 28190], [0, 0, -8663, 31601], [-394, -300, -10483, 31041], [0, 0, -17655, 27604], [0, 0, -9213, 31445], [-922, -411, -8367, 31665], [0, 0, -17634, 27617], [0, 0, -9471, 31368], [-992, -217, -11306, 30738], [0, 0, -21480, 24744], [0, 0, -11769, 30581]] },
    // z143_1 bar base right
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.04354379, 0.03007597, 0.00297990], axes: [3, 2, 1], mirror: 1,
        joints: [[-3588, -8022, -133, 31566], [0, 0, -14160, 29549], [0, 0, -12054, 30469], [108, -164, -10619, 30998], [0, 0, -16771, 28150], [0, 0, -8693, 31593], [-362, -280, -10542, 31021], [0, 0, -17646, 27609], [0, 0, -9207, 31447], [-908, -404, -8404, 31655], [0, 0, -17617, 27628], [0, 0, -9462, 31371], [-982, -215, -11301, 30740], [0, 0, -21407, 24808], [0, 0, -11728, 30596]] },
    // z143_2 pinch base left
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.05728657, 0.05461957, 0.03242777], axes: [3, 2, 1], mirror: 1,
        joints: [[5034, -3372, -876, 32190], [0, 0, -2215, 32692], [0, 0, -2123, 32698], [153, 100, -5805, 32248], [0, 0, -15027, 29118], [0, 0, -7651, 31861], [1131, 326, -13628, 29775], [0, 0, -21343, 24863], [0, 0, -10941, 30886], [618, 460, -12991, 30072], [0, 0, -19379, 26422], [0, 0, -10014, 31199], [40, 53, -13097, 30036], [0, 0, -18155, 27277], [0, 0, -9457, 31373]] },
    // z143_2 pinch base right
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.05720283, 0.05503866, 0.03238513], axes: [3, 2, 1], mirror: 1,
        joints: [[5039, -3334, -907, 32192], [0, 0, -2234, 32691], [0, 0, -2111, 32699], [157, 103, -5762, 32256], [0, 0, -14942, 29162], [0, 0, -7608, 31871], [1139, 356, -13676, 29752], [0, 0, -21339, 24866], [0, 0, -10921, 30894], [587, 457, -12974, 30080], [0, 0, -19370, 26429], [0, 0, -10011, 31200], [40, 53, -13095, 30036], [0, 0, -18151, 27281], [0, 0, -9455, 31373]] },
    // z144_1 bar base left
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.04338877, 0.03062835, 0.00063381], axes: [3, 2, 1], mirror: 1,
        joints: [[-3633, -8140, -689, 31524], [0, 0, -14677, 29296], [0, 0, -12172, 30422], [-154, -71, -9963, 31215], [0, 0, -17097, 27953], [0, 0, -8984, 31511], [150, 94, -10275, 31114], [0, 0, -17750, 27543], [0, 0, -9364, 31400], [-951, -429, -8274, 31688], [0, 0, -17620, 27627], [0, 0, -9439, 31378], [-1039, -229, -11329, 30728], [0, 0, -21324, 24879], [0, 0, -11678, 30615]] },
    // z144_1 bar base right
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.04332045, 0.02980576, 0.00115214], axes: [3, 2, 1], mirror: 1,
        joints: [[-4068, -7928, 392, 31530], [0, 0, -13805, 29717], [0, 0, -12237, 30396], [-160, -80, -10396, 31074], [0, 0, -17229, 27872], [0, 0, -9023, 31500], [107, 75, -10484, 31044], [0, 0, -17716, 27565], [0, 0, -9326, 31412], [-951, -432, -8394, 31656], [0, 0, -17585, 27648], [0, 0, -9405, 31388], [-1052, -234, -11390, 30705], [0, 0, -21453, 24768], [0, 0, -11723, 30598]] },
    // z144_2 pinch base left
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.05926340, 0.05503960, 0.02669860], axes: [3, 2, 1], mirror: 1,
        joints: [[3865, -3598, -1708, 32294], [0, 0, -2721, 32654], [0, 0, -2319, 32685], [213, 149, -5588, 32286], [0, 0, -15205, 29026], [0, 0, -7927, 31794], [173, 80, -12366, 30343], [0, 0, -21523, 24707], [0, 0, -11238, 30780], [118, 54, -13072, 30046], [0, 0, -18950, 26732], [0, 0, -9861, 31248], [-354, -144, -13661, 29781], [0, 0, -17994, 27384], [0, 0, -9349, 31405]] },
    // z144_2 pinch base right
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.05925282, 0.05501043, 0.02674214], axes: [3, 2, 1], mirror: 1,
        joints: [[3871, -3604, -1751, 32290], [0, 0, -2750, 32651], [0, 0, -2324, 32685], [213, 149, -5575, 32288], [0, 0, -15195, 29031], [0, 0, -7924, 31794], [173, 80, -12366, 30343], [0, 0, -21523, 24707], [0, 0, -11238, 30780], [118, 54, -13072, 30046], [0, 0, -18950, 26732], [0, 0, -9861, 31248], [-354, -144, -13661, 29781], [0, 0, -17994, 27384], [0, 0, -9349, 31405]] },
    // z146_1 palm base left
    HandFit { centre: [-0.0136500, 0.0000000, 0.0040001], offset: [0.02121333, 0.03189698, 0.00220709], axes: [2, -3, 1], mirror: 1,
        joints: [[3413, -2752, 775, 32463], [0, 0, -4820, 32411], [0, 0, -1521, 32732], [3, -751, -3091, 32612], [0, 0, -6798, 32054], [0, 0, -3139, 32616], [91, 228, -3157, 32614], [0, 0, -6775, 32059], [0, 0, -3125, 32618], [40, 422, -2531, 32666], [0, 0, -6147, 32185], [0, 0, -2899, 32639], [-51, 823, -2011, 32695], [0, 0, -5706, 32266], [0, 0, -2762, 32650]] },
    // z146_1 palm base right
    HandFit { centre: [-0.0136500, 0.0000000, 0.0040001], offset: [0.02275973, 0.03332209, 0.00212703], axes: [2, -3, 1], mirror: 1,
        joints: [[3664, -2882, -753, 32425], [0, 0, -4816, 32411], [0, 0, -1521, 32732], [3, -751, -3091, 32612], [0, 0, -6798, 32054], [0, 0, -3139, 32616], [91, 228, -3157, 32614], [0, 0, -6775, 32059], [0, 0, -3125, 32618], [40, 422, -2531, 32666], [0, 0, -6147, 32185], [0, 0, -2899, 32639], [-51, 823, -2011, 32695], [0, 0, -5706, 32266], [0, 0, -2762, 32650]] },
    // z146_2 palm base left
    HandFit { centre: [-0.0276500, 0.0000000, 0.0040001], offset: [0.01665580, 0.03353410, 0.00967850], axes: [2, -3, 1], mirror: 1,
        joints: [[1771, -3390, -1797, 32493], [0, 0, -4380, 32473], [0, 0, -1524, 32732], [25, -782, -4566, 32438], [0, 0, -7910, 31798], [0, 0, -3567, 32572], [123, 263, -4558, 32447], [0, 0, -7850, 31813], [0, 0, -3532, 32576], [33, 399, -3406, 32587], [0, 0, -7032, 32004], [0, 0, -3269, 32604], [-89, 778, -2640, 32651], [0, 0, -6468, 32122], [0, 0, -3096, 32620]] },
    // z146_2 palm base right
    HandFit { centre: [-0.0276500, 0.0000000, 0.0040001], offset: [0.01667758, 0.03366466, 0.00960799], axes: [2, -3, 1], mirror: 1,
        joints: [[1768, -3396, -1769, 32494], [0, 0, -4382, 32473], [0, 0, -1524, 32732], [25, -782, -4567, 32438], [0, 0, -7910, 31798], [0, 0, -3567, 32572], [123, 263, -4558, 32447], [0, 0, -7850, 31813], [0, 0, -3532, 32576], [33, 399, -3406, 32587], [0, 0, -7032, 32004], [0, 0, -3269, 32604], [-89, 778, -2640, 32651], [0, 0, -6468, 32122], [0, 0, -3096, 32620]] },
    // z147_1 bar base left
    HandFit { centre: [-0.0287646, 0.0001337, 0.0118509], offset: [0.03440647, 0.03723216, 0.00233817], axes: [3, 2, 1], mirror: 1,
        joints: [[-1292, -5815, 764, 32212], [0, 0, -13804, 29718], [0, 0, -14518, 29375], [-38, -10, -8731, 31582], [0, 0, -16818, 28122], [0, 0, -8958, 31519], [-127, -104, -9223, 31442], [0, 0, -17638, 27615], [0, 0, -9343, 31407], [-1220, -713, -6681, 32048], [0, 0, -16969, 28031], [0, 0, -9104, 31477], [-1733, -394, -10316, 31050], [0, 0, -23085, 23254], [0, 0, -12648, 30227]] },
    // z147_1 bar base right
    HandFit { centre: [-0.0287646, 0.0001337, 0.0118509], offset: [0.03435546, 0.03761271, 0.00275649], axes: [3, 2, 1], mirror: 1,
        joints: [[-1086, -5888, 440, 32212], [0, 0, -14117, 29570], [0, 0, -14474, 29397], [-38, -11, -8707, 31589], [0, 0, -16747, 28164], [0, 0, -8941, 31524], [-129, -105, -9240, 31437], [0, 0, -17602, 27638], [0, 0, -9334, 31410], [-1246, -744, -6657, 32051], [0, 0, -16912, 28066], [0, 0, -9083, 31483], [-1725, -394, -10327, 31047], [0, 0, -23010, 23328], [0, 0, -12618, 30240]] },
    // z147_2 pinch base left
    HandFit { centre: [-0.0457646, 0.0000381, 0.0118509], offset: [0.05606827, 0.05541498, 0.02110213], axes: [3, 2, 1], mirror: 1,
        joints: [[3743, -6668, -2789, 31740], [0, 0, -3241, 32606], [0, 0, -2811, 32646], [206, 95, -5044, 32376], [0, 0, -14624, 29323], [0, 0, -7467, 31905], [-92, -45, -12783, 30171], [0, 0, -21368, 24841], [0, 0, -11113, 30825], [-1, 0, -13314, 29940], [0, 0, -18970, 26717], [0, 0, -9855, 31250], [-118, -38, -13497, 29858], [0, 0, -17902, 27444], [0, 0, -9311, 31416]] },
    // z147_2 pinch base right
    HandFit { centre: [-0.0457646, 0.0000381, 0.0118509], offset: [0.05625246, 0.05524519, 0.02133235], axes: [3, 2, 1], mirror: 1,
        joints: [[3893, -6758, -2832, 31699], [0, 0, -3103, 32620], [0, 0, -2511, 32671], [202, 92, -5136, 32361], [0, 0, -14582, 29344], [0, 0, -7428, 31914], [-92, -45, -12783, 30171], [0, 0, -21368, 24841], [0, 0, -11113, 30825], [-1, 0, -13314, 29940], [0, 0, -18970, 26717], [0, 0, -9855, 31250], [-118, -38, -13497, 29858], [0, 0, -17902, 27444], [0, 0, -9311, 31416]] },
    // z150_1 bar base left
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.04323522, 0.03069085, -0.00067083], axes: [3, 2, 1], mirror: 1,
        joints: [[-3807, -8001, -651, 31540], [0, 0, -14744, 29263], [0, 0, -12323, 30362], [-162, -73, -9871, 31244], [0, 0, -17217, 27879], [0, 0, -9059, 31490], [127, 66, -10194, 31141], [0, 0, -17754, 27541], [0, 0, -9378, 31396], [-960, -417, -8278, 31687], [0, 0, -17647, 27609], [0, 0, -9465, 31370], [-992, -208, -11299, 30740], [0, 0, -21386, 24826], [0, 0, -11746, 30589]] },
    // z150_1 bar base right
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.04297574, 0.03048218, -0.00049122], axes: [3, 2, 1], mirror: 1,
        joints: [[-4158, -7860, 266, 31536], [0, 0, -13734, 29750], [0, 0, -12344, 30353], [-141, -63, -9989, 31207], [0, 0, -17299, 27828], [0, 0, -9094, 31480], [135, 70, -10259, 31119], [0, 0, -17796, 27513], [0, 0, -9394, 31391], [-941, -401, -8172, 31715], [0, 0, -17589, 27646], [0, 0, -9436, 31379], [-1002, -209, -11273, 30750], [0, 0, -21482, 24743], [0, 0, -11782, 30576]] },
    // z150_2 pinch base left
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.05730728, 0.05454956, 0.03237087], axes: [3, 2, 1], mirror: 1,
        joints: [[5038, -3328, -853, 32195], [0, 0, -2183, 32694], [0, 0, -2106, 32699], [152, 100, -5812, 32247], [0, 0, -15033, 29115], [0, 0, -7653, 31861], [1142, 328, -13629, 29774], [0, 0, -21354, 24853], [0, 0, -10946, 30885], [619, 460, -12989, 30072], [0, 0, -19376, 26424], [0, 0, -10012, 31200], [40, 53, -13096, 30036], [0, 0, -18154, 27278], [0, 0, -9457, 31373]] },
    // z150_2 pinch base right
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.05720467, 0.05504203, 0.03238552], axes: [3, 2, 1], mirror: 1,
        joints: [[5039, -3334, -907, 32192], [0, 0, -2234, 32691], [0, 0, -2111, 32699], [157, 103, -5761, 32256], [0, 0, -14941, 29162], [0, 0, -7607, 31872], [1135, 366, -13676, 29753], [0, 0, -21341, 24865], [0, 0, -10912, 30897], [586, 457, -12975, 30080], [0, 0, -19370, 26429], [0, 0, -10009, 31201], [40, 53, -13095, 30036], [0, 0, -18150, 27281], [0, 0, -9454, 31373]] },
    // z174_1 bar base left
    HandFit { centre: [-0.0287646, 0.0001337, 0.0118509], offset: [0.03455354, 0.03697366, 0.00239016], axes: [3, 2, 1], mirror: 1,
        joints: [[-1109, -5978, 877, 32186], [0, 0, -13952, 29648], [0, 0, -14492, 29388], [-11, 10, -9128, 31470], [0, 0, -16524, 28296], [0, 0, -8841, 31552], [-58, -23, -9489, 31363], [0, 0, -17486, 27711], [0, 0, -9342, 31407], [-1301, -609, -6778, 32026], [0, 0, -16945, 28045], [0, 0, -9248, 31435], [-1598, -399, -10369, 31039], [0, 0, -22935, 23402], [0, 0, -12690, 30210]] },
    // z174_1 bar base right
    HandFit { centre: [-0.0287646, 0.0001337, 0.0118509], offset: [0.03455260, 0.03714876, 0.00235863], axes: [3, 2, 1], mirror: 1,
        joints: [[-1216, -6032, 981, 32169], [0, 0, -13968, 29641], [0, 0, -14539, 29365], [-10, 11, -9101, 31478], [0, 0, -16551, 28280], [0, 0, -8843, 31551], [-58, -23, -9475, 31367], [0, 0, -17493, 27707], [0, 0, -9326, 31412], [-1310, -609, -6702, 32042], [0, 0, -16927, 28056], [0, 0, -9229, 31441], [-1610, -399, -10346, 31047], [0, 0, -23029, 23310], [0, 0, -12730, 30193]] },
    // z174_2 pinch base left
    HandFit { centre: [-0.0457646, 0.0000381, 0.0118509], offset: [0.05633881, 0.05640325, 0.02222684], axes: [3, 2, 1], mirror: 1,
        joints: [[3818, -6270, -2470, 31838], [0, 0, -3152, 32615], [0, 0, -2620, 32662], [230, 44, -5154, 32358], [0, 0, -14237, 29513], [0, 0, -7221, 31961], [-184, -78, -12648, 30227], [0, 0, -21351, 24856], [0, 0, -10966, 30878], [-16, -5, -13230, 29977], [0, 0, -18885, 26777], [0, 0, -9791, 31270], [-150, -48, -13437, 29885], [0, 0, -17818, 27499], [0, 0, -9264, 31430]] },
    // z174_2 pinch base right
    HandFit { centre: [-0.0457646, 0.0000381, 0.0118509], offset: [0.05633177, 0.05643351, 0.02223051], axes: [3, 2, 1], mirror: 1,
        joints: [[3809, -6293, -2457, 31836], [0, 0, -3144, 32616], [0, 0, -2620, 32662], [230, 45, -5148, 32359], [0, 0, -14232, 29515], [0, 0, -7220, 31962], [-184, -78, -12648, 30227], [0, 0, -21351, 24856], [0, 0, -10966, 30878], [-16, -5, -13230, 29977], [0, 0, -18885, 26777], [0, 0, -9791, 31270], [-150, -48, -13437, 29885], [0, 0, -17818, 27499], [0, 0, -9264, 31430]] },
    // z175_1 bar base left
    HandFit { centre: [-0.0291040, 0.0001406, 0.0181280], offset: [0.04061129, 0.03571277, 0.00274094], axes: [3, 2, 1], mirror: 1,
        joints: [[-723, -8721, -1987, 31514], [0, 0, -13469, 29871], [0, 0, -9089, 31481], [22, 18, -9451, 31375], [0, 0, -15966, 28614], [0, 0, -8332, 31690], [88, 52, -10163, 31151], [0, 0, -16300, 28425], [0, 0, -8526, 31638], [-178, -104, -8671, 31598], [0, 0, -15000, 29132], [0, 0, -7964, 31785], [-863, -648, -6893, 32015], [0, 0, -13644, 29791], [0, 0, -7352, 31931]] },
    // z175_1 bar base right
    HandFit { centre: [-0.0291040, 0.0001406, 0.0181280], offset: [0.04097755, 0.03626236, 0.00293455], axes: [3, 2, 1], mirror: 1,
        joints: [[-756, -8754, -1985, 31504], [0, 0, -13857, 29693], [0, 0, -9263, 31430], [22, 18, -9350, 31405], [0, 0, -15871, 28667], [0, 0, -8306, 31697], [86, 50, -10060, 31184], [0, 0, -16205, 28479], [0, 0, -8503, 31644], [-182, -107, -8591, 31620], [0, 0, -14933, 29166], [0, 0, -7950, 31788], [-895, -551, -6860, 32024], [0, 0, -13520, 29848], [0, 0, -7323, 31938]] },
    // z175_2 pinch base left
    HandFit { centre: [-0.0470823, 0.0000661, 0.0181280], offset: [0.06016079, 0.05301450, 0.02253833], axes: [3, 2, 1], mirror: 1,
        joints: [[5027, -3126, -1916, 32171], [0, 0, -3178, 32612], [0, 0, -2991, 32630], [167, 135, -4942, 32391], [0, 0, -16338, 28403], [0, 0, -8335, 31689], [657, 301, -11357, 30727], [0, 0, -22403, 23912], [0, 0, -11552, 30663], [301, 227, -12112, 30444], [0, 0, -19300, 26480], [0, 0, -10038, 31192], [-142, -40, -12893, 30124], [0, 0, -18076, 27330], [0, 0, -9408, 31387]] },
    // z175_2 pinch base right
    HandFit { centre: [-0.0470823, 0.0000661, 0.0181280], offset: [0.06012309, 0.05315344, 0.02250167], axes: [3, 2, 1], mirror: 1,
        joints: [[5011, -3168, -1901, 32170], [0, 0, -3166, 32614], [0, 0, -3009, 32629], [163, 133, -4984, 32385], [0, 0, -16360, 28391], [0, 0, -8344, 31687], [657, 301, -11370, 30723], [0, 0, -22408, 23907], [0, 0, -11555, 30662], [301, 227, -12117, 30442], [0, 0, -19302, 26479], [0, 0, -10039, 31191], [-142, -40, -12895, 30123], [0, 0, -18077, 27330], [0, 0, -9408, 31387]] },
    // z176_1 bar base left
    HandFit { centre: [-0.0290829, 0.0001406, 0.0181280], offset: [0.03982850, 0.03594565, 0.00214602], axes: [3, 2, 1], mirror: 1,
        joints: [[-1220, -8279, -2108, 31610], [0, 0, -13561, 29829], [0, 0, -8853, 31548], [57, 36, -9537, 31348], [0, 0, -15899, 28651], [0, 0, -8274, 31705], [42, 23, -10199, 31139], [0, 0, -16318, 28415], [0, 0, -8514, 31642], [-181, -107, -8591, 31620], [0, 0, -15067, 29097], [0, 0, -7969, 31783], [-948, -885, -6903, 32005], [0, 0, -13564, 29828], [0, 0, -7143, 31979]] },
    // z176_1 bar base right
    HandFit { centre: [-0.0290829, 0.0001406, 0.0181280], offset: [0.04028604, 0.03616882, 0.00283710], axes: [3, 2, 1], mirror: 1,
        joints: [[-1290, -8292, -2056, 31607], [0, 0, -13624, 29800], [0, 0, -8872, 31543], [57, 36, -9469, 31369], [0, 0, -15836, 28686], [0, 0, -8257, 31709], [40, 22, -10125, 31163], [0, 0, -16246, 28456], [0, 0, -8496, 31646], [-182, -108, -8559, 31629], [0, 0, -15041, 29111], [0, 0, -7964, 31785], [-991, -598, -6713, 32051], [0, 0, -13733, 29750], [0, 0, -7349, 31932]] },
    // z176_2 pinch base left
    HandFit { centre: [-0.0470813, 0.0000661, 0.0181280], offset: [0.06003545, 0.05284610, 0.02101534], axes: [3, 2, 1], mirror: 1,
        joints: [[5029, -3079, -2107, 32163], [0, 0, -3138, 32616], [0, 0, -2731, 32653], [70, 141, -5115, 32365], [0, 0, -16157, 28507], [0, 0, -8194, 31726], [601, 291, -11546, 30658], [0, 0, -22610, 23717], [0, 0, -11555, 30662], [298, 203, -12328, 30357], [0, 0, -19337, 26453], [0, 0, -10049, 31188], [-162, -50, -13035, 30062], [0, 0, -18118, 27302], [0, 0, -9426, 31382]] },
    // z176_2 pinch base right
    HandFit { centre: [-0.0470813, 0.0000661, 0.0181280], offset: [0.05989770, 0.05297575, 0.02120477], axes: [3, 2, 1], mirror: 1,
        joints: [[5018, -3086, -2052, 32168], [0, 0, -3106, 32619], [0, 0, -2733, 32653], [121, 134, -5213, 32349], [0, 0, -16071, 28555], [0, 0, -8105, 31749], [601, 291, -11546, 30658], [0, 0, -22610, 23717], [0, 0, -11555, 30662], [298, 203, -12328, 30357], [0, 0, -19337, 26453], [0, 0, -10049, 31188], [-162, -50, -13035, 30062], [0, 0, -18118, 27302], [0, 0, -9426, 31382]] },
    // z179_1 bar base left
    HandFit { centre: [-0.0277433, 0.0000640, 0.0180130], offset: [0.05616009, 0.03648639, -0.00503683], axes: [3, 1, -2], mirror: 2,
        joints: [[-3073, -10716, -3323, 30633], [0, 0, -11482, 30689], [0, 0, -8262, 31708], [19, 38, -8382, 31677], [0, 0, -14720, 29275], [0, 0, -7573, 31880], [58, 103, -8907, 31533], [0, 0, -15026, 29119], [0, 0, -7860, 31810], [-385, -246, -8030, 31765], [0, 0, -14724, 29273], [0, 0, -7524, 31892], [-367, -267, -8877, 31538], [0, 0, -15177, 29040], [0, 0, -7781, 31830]] },
    // z179_1 bar base right
    HandFit { centre: [-0.0277433, 0.0000640, 0.0180130], offset: [0.05512891, 0.03701492, -0.00262891], axes: [3, 1, -2], mirror: 2,
        joints: [[-3714, -11252, -2511, 30446], [0, 0, -11471, 30694], [0, 0, -8224, 31718], [20, 36, -8072, 31757], [0, 0, -14527, 29371], [0, 0, -7508, 31895], [56, 34, -8662, 31601], [0, 0, -14841, 29213], [0, 0, -7673, 31856], [-284, -176, -7254, 31952], [0, 0, -13977, 29636], [0, 0, -7297, 31944], [-306, -170, -7276, 31947], [0, 0, -14074, 29590], [0, 0, -7309, 31941]] },
    // z179_2 pinch base left
    HandFit { centre: [-0.0438191, -0.0000760, 0.0178785], offset: [0.04666680, 0.05390675, 0.02902761], axes: [3, 1, -2], mirror: 2,
        joints: [[4805, -4441, -791, 32097], [0, 0, -2751, 32651], [0, 0, -3639, 32564], [-3, -37, -6776, 32059], [0, 0, -12926, 30110], [0, 0, -6658, 32084], [831, 444, -10676, 30965], [0, 0, -15097, 29082], [0, 0, -7838, 31816], [495, 334, -11755, 30580], [0, 0, -15964, 28615], [0, 0, -8358, 31683], [113, 120, -12146, 30432], [0, 0, -16277, 28438], [0, 0, -8548, 31632]] },
    // z179_2 pinch base right
    HandFit { centre: [-0.0438191, -0.0000760, 0.0178785], offset: [0.04675477, 0.05189374, 0.03003130], axes: [3, 1, -2], mirror: 2,
        joints: [[4777, -4449, -659, 32103], [0, 0, -2360, 32682], [0, 0, -3716, 32556], [35, 30, -6016, 32210], [0, 0, -12470, 30302], [0, 0, -6486, 32119], [835, 437, -10421, 31051], [0, 0, -14948, 29159], [0, 0, -7775, 31831], [496, 333, -11669, 30613], [0, 0, -15914, 28643], [0, 0, -8336, 31689], [113, 120, -12109, 30447], [0, 0, -16256, 28450], [0, 0, -8539, 31635]] },
    // z186_1 bar base left
    HandFit { centre: [-0.0290915, 0.0001406, 0.0181280], offset: [0.03998006, 0.03571622, 0.00232420], axes: [3, 2, 1], mirror: 1,
        joints: [[-733, -8613, -2005, 31543], [0, 0, -13571, 29825], [0, 0, -9056, 31491], [27, 21, -9467, 31369], [0, 0, -16010, 28589], [0, 0, -8348, 31686], [88, 51, -10166, 31150], [0, 0, -16371, 28384], [0, 0, -8547, 31633], [-172, -103, -8617, 31613], [0, 0, -15104, 29079], [0, 0, -7986, 31779], [-875, -813, -7003, 31988], [0, 0, -13518, 29849], [0, 0, -7075, 31994]] },
    // z186_1 bar base right
    HandFit { centre: [-0.0290915, 0.0001406, 0.0181280], offset: [0.04079170, 0.03610369, 0.00277300], axes: [3, 2, 1], mirror: 1,
        joints: [[-797, -8729, -2000, 31510], [0, 0, -13857, 29693], [0, 0, -9191, 31452], [27, 21, -9367, 31399], [0, 0, -15917, 28641], [0, 0, -8323, 31692], [86, 50, -10057, 31185], [0, 0, -16270, 28442], [0, 0, -8523, 31639], [-175, -105, -8550, 31631], [0, 0, -15047, 29108], [0, 0, -7974, 31782], [-971, -590, -6785, 32037], [0, 0, -13720, 29756], [0, 0, -7328, 31937]] },
    // z186_2 pinch base left
    HandFit { centre: [-0.0470973, 0.0000661, 0.0181280], offset: [0.06054654, 0.05387923, 0.01696191], axes: [3, 2, 1], mirror: 1,
        joints: [[4969, -3319, -2914, 32085], [0, 0, -3547, 32574], [0, 0, -2862, 32642], [76, 117, -5192, 32353], [0, 0, -15768, 28723], [0, 0, -7983, 31780], [-3, -9, -11328, 30747], [0, 0, -22459, 23860], [0, 0, -11398, 30721], [-61, -28, -12809, 30160], [0, 0, -19440, 26378], [0, 0, -10055, 31186], [-142, -45, -13182, 29998], [0, 0, -18120, 27301], [0, 0, -9421, 31384]] },
    // z186_2 pinch base right
    HandFit { centre: [-0.0470973, 0.0000661, 0.0181280], offset: [0.06055170, 0.05397340, 0.01675350], axes: [3, 2, 1], mirror: 1,
        joints: [[4943, -3236, -2745, 32113], [0, 0, -3383, 32592], [0, 0, -2823, 32645], [75, 116, -5245, 32344], [0, 0, -15791, 28711], [0, 0, -7993, 31777], [-3, -9, -11345, 30740], [0, 0, -22465, 23854], [0, 0, -11401, 30720], [-61, -28, -12815, 30157], [0, 0, -19442, 26376], [0, 0, -10056, 31186], [-142, -45, -13184, 29997], [0, 0, -18121, 27300], [0, 0, -9421, 31383]] },
    // z190_1 bar base left
    HandFit { centre: [-0.0295934, 0.0001337, 0.0118509], offset: [0.03447687, 0.03482783, 0.00179085], axes: [3, 2, 1], mirror: 1,
        joints: [[-2163, -6407, 2464, 31967], [0, 0, -13528, 29844], [0, 0, -15151, 29054], [-151, -61, -10505, 31037], [0, 0, -15579, 28827], [0, 0, -8143, 31739], [-5, -24, -10606, 31003], [0, 0, -16722, 28179], [0, 0, -8805, 31562], [-993, -524, -7957, 31766], [0, 0, -16149, 28511], [0, 0, -8607, 31616], [-1228, -319, -10678, 30952], [0, 0, -22810, 23524], [0, 0, -12470, 30302]] },
    // z190_1 bar base right
    HandFit { centre: [-0.0295934, 0.0001337, 0.0118509], offset: [0.03485836, 0.03501308, 0.00220946], axes: [3, 2, 1], mirror: 1,
        joints: [[-2068, -6574, 2166, 31961], [0, 0, -14058, 29598], [0, 0, -15152, 29053], [-151, -60, -10396, 31074], [0, 0, -15511, 28863], [0, 0, -8117, 31746], [-2, -22, -10491, 31042], [0, 0, -16657, 28218], [0, 0, -8783, 31568], [-1000, -526, -7856, 31791], [0, 0, -16144, 28514], [0, 0, -8617, 31614], [-1241, -320, -10661, 30958], [0, 0, -22859, 23476], [0, 0, -12507, 30286]] },
    // z190_2 pinch base left
    HandFit { centre: [-0.0473582, 0.0000381, 0.0118509], offset: [0.05080040, 0.05542090, 0.03299470], axes: [3, 2, 1], mirror: 1,
        joints: [[3629, -6512, -2623, 31800], [0, 0, -3241, 32606], [0, 0, -2850, 32643], [346, 233, -4857, 32402], [0, 0, -14402, 29432], [0, 0, -7736, 31841], [1206, 288, -12759, 30155], [0, 0, -17147, 27923], [0, 0, -8818, 31558], [339, 385, -11927, 30515], [0, 0, -16046, 28569], [0, 0, -8391, 31674], [106, 101, -12528, 30277], [0, 0, -16389, 28374], [0, 0, -8589, 31621]] },
    // z191_1 palm base left
    HandFit { centre: [-0.0235934, 0.0001337, 0.0037239], offset: [0.02730300, 0.03444960, -0.00266820], axes: [2, -3, 1], mirror: 1,
        joints: [[5117, -4224, -4261, 31804], [0, 0, -6701, 32075], [0, 0, -1661, 32725], [135, -369, -2556, 32665], [0, 0, -5565, 32291], [0, 0, -2602, 32664], [38, 146, -2792, 32647], [0, 0, -5674, 32272], [0, 0, -2642, 32660], [10, 315, -2275, 32686], [0, 0, -5324, 32332], [0, 0, -2548, 32668], [-121, 611, -2112, 32693], [0, 0, -5225, 32348], [0, 0, -2544, 32668]] },
    // z191_2 palm base left
    HandFit { centre: [-0.0473582, 0.0000381, 0.0037239], offset: [0.02460740, 0.02992221, 0.00433546], axes: [2, -3, 1], mirror: 1,
        joints: [[4604, -2108, -3023, 32232], [0, 0, -5816, 32247], [0, 0, -1566, 32730], [14, -697, -4204, 32489], [0, 0, -7532, 31890], [0, 0, -3431, 32587], [109, 247, -4222, 32493], [0, 0, -7501, 31897], [0, 0, -3404, 32590], [11, 315, -3379, 32591], [0, 0, -6813, 32051], [0, 0, -3173, 32613], [-160, 633, -2979, 32625], [0, 0, -6393, 32137], [0, 0, -3028, 32627]] },
    // z191_2 palm base right
    HandFit { centre: [-0.0473582, 0.0000381, 0.0037239], offset: [0.02452831, 0.02970947, 0.00446408], axes: [2, -3, 1], mirror: 1,
        joints: [[4577, -2033, -2564, 32280], [0, 0, -5954, 32222], [0, 0, -1566, 32730], [14, -697, -4204, 32489], [0, 0, -7532, 31890], [0, 0, -3431, 32587], [109, 247, -4222, 32493], [0, 0, -7501, 31897], [0, 0, -3404, 32590], [11, 315, -3379, 32591], [0, 0, -6813, 32051], [0, 0, -3173, 32613], [-160, 633, -2979, 32625], [0, 0, -6393, 32137], [0, 0, -3028, 32627]] },
    // z199_1 bar base left
    HandFit { centre: [-0.0297420, 0.0000000, 0.0057251], offset: [0.01870977, 0.03918036, 0.01755382], axes: [3, 2, 1], mirror: 1,
        joints: [[10825, -4563, -4090, 30314], [0, 0, -13365, 29917], [0, 0, -12816, 30157], [-1098, -88, -10269, 31097], [0, 0, -23632, 22698], [0, 0, -13049, 30057], [-348, -601, -11254, 30766], [0, 0, -24818, 21394], [0, 0, -11826, 30559], [-367, 118, -6951, 32019], [0, 0, -22794, 23539], [0, 0, -12963, 30094], [1472, 114, -8081, 31720], [0, 0, -21430, 24788], [0, 0, -11326, 30747]] },
    // z199_1 bar base right
    HandFit { centre: [-0.0297420, 0.0000000, 0.0057251], offset: [0.01642422, 0.04258045, 0.01789891], axes: [3, 2, 1], mirror: 1,
        joints: [[11481, -3906, -3906, 30189], [0, 0, -12907, 30118], [0, 0, -12424, 30320], [-1142, 29, -11527, 30651], [0, 0, -24198, 22094], [0, 0, -12820, 30155], [530, 301, -10310, 31097], [0, 0, -24086, 22216], [0, 0, -13311, 29942], [125, 49, -8181, 31729], [0, 0, -22413, 23903], [0, 0, -13280, 29955], [936, 339, -10185, 31128], [0, 0, -21653, 24594], [0, 0, -11673, 30617]] },
    // z199_2 pinch base left
    HandFit { centre: [-0.0470577, 0.0000000, 0.0065844], offset: [0.05248382, 0.05540319, 0.01811212], axes: [3, 2, 1], mirror: 1,
        joints: [[4786, -3830, -3510, 31997], [0, 0, -4176, 32500], [0, 0, -2862, 32642], [233, 131, -7385, 31923], [0, 0, -14434, 29417], [0, 0, -7305, 31942], [-92, -32, -13608, 29807], [0, 0, -19936, 26004], [0, 0, -10214, 31134], [3, 14, -13268, 29960], [0, 0, -18060, 27341], [0, 0, -9379, 31396], [-130, -42, -13401, 29901], [0, 0, -17338, 27804], [0, 0, -9019, 31501]] },
    // z199_2 pinch base right
    HandFit { centre: [-0.0470577, 0.0000000, 0.0065844], offset: [0.05252729, 0.05516013, 0.01745766], axes: [3, 2, 1], mirror: 1,
        joints: [[4647, -3983, -3242, 32027], [0, 0, -4080, 32512], [0, 0, -2962, 32633], [204, 104, -7231, 31958], [0, 0, -14376, 29445], [0, 0, -7277, 31949], [-62, -30, -13412, 29896], [0, 0, -19864, 26059], [0, 0, -10189, 31143], [-10, -3, -13451, 29879], [0, 0, -18149, 27282], [0, 0, -9415, 31385], [-130, -42, -13483, 29864], [0, 0, -17377, 27780], [0, 0, -9037, 31496]] },
    // z200_1 palm base left
    HandFit { centre: [-0.0168711, -0.0019377, 0.0026999], offset: [0.01695223, 0.03102743, 0.00759096], axes: [2, -3, 1], mirror: 1,
        joints: [[2808, 182, 912, 32633], [0, 0, -4680, 32431], [0, 0, -1667, 32725], [8, -752, -3387, 32583], [0, 0, -6970, 32017], [0, 0, -3210, 32609], [93, 227, -3525, 32576], [0, 0, -6987, 32013], [0, 0, -3208, 32610], [0, 289, -3012, 32627], [0, 0, -6440, 32128], [0, 0, -3013, 32628], [-133, 670, -2678, 32650], [0, 0, -6073, 32199], [0, 0, -2891, 32639]] },
    // z200_1 palm base right
    HandFit { centre: [-0.0168711, -0.0019377, 0.0026999], offset: [0.01353203, 0.02731628, 0.01226801], axes: [2, -3, 1], mirror: 1,
        joints: [[2525, -634, 1165, 32643], [0, 0, -6131, 32188], [0, 0, -1667, 32725], [8, -752, -3387, 32583], [0, 0, -6970, 32017], [0, 0, -3210, 32609], [93, 227, -3525, 32576], [0, 0, -6987, 32013], [0, 0, -3208, 32610], [0, 289, -3012, 32627], [0, 0, -6440, 32128], [0, 0, -3013, 32628], [-133, 670, -2678, 32650], [0, 0, -6073, 32199], [0, 0, -2891, 32639]] },
    // z200_2 palm base left
    HandFit { centre: [-0.0337218, -0.0017353, 0.0036935], offset: [0.00813369, 0.03858368, 0.01153942], axes: [2, -3, 1], mirror: 1,
        joints: [[-1615, -3029, -2452, 32494], [0, 0, -4688, 32430], [0, 0, -1784, 32718], [191, -581, -4738, 32417], [0, 0, -8128, 31743], [0, 0, -3645, 32564], [131, 262, -4803, 32412], [0, 0, -8068, 31758], [0, 0, -3606, 32568], [37, 401, -3723, 32552], [0, 0, -7262, 31952], [0, 0, -3350, 32595], [-126, 724, -3047, 32617], [0, 0, -6736, 32067], [0, 0, -3188, 32612]] },
    // z200_2 palm base right
    HandFit { centre: [-0.0337218, -0.0017353, 0.0036935], offset: [0.00838330, 0.03147713, 0.01361791], axes: [2, -3, 1], mirror: 1,
        joints: [[-1036, -833, -4370, 32447], [0, 0, -4102, 32509], [0, 0, -1784, 32718], [222, -594, -4662, 32427], [0, 0, -8128, 31743], [0, 0, -3645, 32564], [131, 262, -4802, 32412], [0, 0, -8068, 31758], [0, 0, -3606, 32568], [37, 401, -3723, 32552], [0, 0, -7262, 31952], [0, 0, -3350, 32595], [-126, 724, -3047, 32617], [0, 0, -6736, 32067], [0, 0, -3188, 32612]] },
    // z217_1 wrap base left
    HandFit { centre: [0.0000000, 0.0000000, 0.0780000], offset: [0.04538038, 0.02791903, 0.00346262], axes: [2, 1, 3], mirror: 1,
        joints: [[4447, -4422, 3883, 31926], [0, 0, -13721, 29756], [0, 0, -56, 32767], [-15, 5, -10646, 30989], [0, 0, -16188, 28489], [0, 0, -8321, 31693], [28, 8, -9869, 31245], [0, 0, -15867, 28669], [0, 0, -8233, 31716], [-110, -61, -8641, 31607], [0, 0, -15060, 29101], [0, 0, -7894, 31802], [-730, -445, -6965, 32007], [0, 0, -13989, 29631], [0, 0, -7431, 31913]] },
    // z217_1 wrap base right
    HandFit { centre: [0.0000000, 0.0000000, 0.0780000], offset: [0.04590040, 0.02876203, 0.00333676], axes: [2, 1, 3], mirror: 1,
        joints: [[4486, -4520, 3816, 31915], [0, 0, -13730, 29752], [0, 0, -47, 32767], [-39, -16, -10179, 31146], [0, 0, -16019, 28584], [0, 0, -8241, 31714], [67, 40, -11504, 30681], [0, 0, -16869, 28091], [0, 0, -8650, 31605], [-177, 376, -10015, 31196], [0, 0, -15701, 28760], [0, 0, -8264, 31708], [-831, -515, -6607, 32079], [0, 0, -13725, 29754], [0, 0, -7307, 31942]] },
    // z301_1 round base left
    HandFit { centre: [-0.0250037, 0.0000593, 0.0318404], offset: [0.03675248, 0.03575738, 0.00368309], axes: [1, -2, 3], mirror: 1,
        joints: [[-2258, -11433, -5539, 30119], [0, 0, -6975, 32016], [0, 0, -6074, 32199], [86, 64, -9661, 31310], [0, 0, -14710, 29280], [0, 0, -7263, 31952], [196, -30, -9334, 31409], [0, 0, -14641, 29314], [0, 0, -7267, 31951], [-440, -480, -8969, 31509], [0, 0, -14111, 29573], [0, 0, -7069, 31995], [-640, -377, -11567, 30648], [0, 0, -14932, 29167], [0, 0, -7425, 31915]] },
    // z301_1 round base right
    HandFit { centre: [-0.0250037, 0.0000593, 0.0318404], offset: [0.03675127, 0.03575655, 0.00368441], axes: [1, -2, 3], mirror: 1,
        joints: [[-2258, -11434, -5539, 30119], [0, 0, -6975, 32016], [0, 0, -6074, 32199], [86, 65, -9663, 31309], [0, 0, -14711, 29279], [0, 0, -7263, 31952], [196, -30, -9331, 31410], [0, 0, -14639, 29315], [0, 0, -7266, 31951], [-440, -480, -8969, 31509], [0, 0, -14111, 29573], [0, 0, -7069, 31995], [-640, -377, -11567, 30648], [0, 0, -14932, 29167], [0, 0, -7425, 31915]] },
    // z301_2 round base left
    HandFit { centre: [-0.0395037, 0.0000526, 0.0319216], offset: [0.03499101, 0.01479730, 0.01011246], axes: [1, -2, 3], mirror: 1,
        joints: [[-4911, -7817, -4054, 31177], [0, 0, -10561, 31018], [0, 0, -11511, 30679], [-1122, -713, -15438, 28872], [0, 0, -18200, 27247], [0, 0, -9102, 31478], [-908, -494, -14352, 29439], [0, 0, -17540, 27677], [0, 0, -8864, 31545], [-1507, -723, -14409, 29381], [0, 0, -16686, 28200], [0, 0, -8501, 31645], [-1614, -530, -19300, 26425], [0, 0, -16106, 28535], [0, 0, -7626, 31867]] },
    // z301_2 round base right
    HandFit { centre: [-0.0395037, 0.0000526, 0.0319216], offset: [0.03499966, 0.01481982, 0.01008667], axes: [1, -2, 3], mirror: 1,
        joints: [[-4914, -7809, -4047, 31180], [0, 0, -10563, 31018], [0, 0, -11510, 30679], [-1124, -714, -15448, 28866], [0, 0, -18192, 27253], [0, 0, -9096, 31479], [-900, -491, -14343, 29443], [0, 0, -17536, 27679], [0, 0, -8864, 31545], [-1512, -727, -14423, 29374], [0, 0, -16685, 28201], [0, 0, -8500, 31645], [-1614, -530, -19305, 26421], [0, 0, -16106, 28536], [0, 0, -7626, 31867]] },
    // z302_1 round base left
    HandFit { centre: [-0.0170037, -0.0002287, 0.0348037], offset: [0.04385047, 0.02796648, 0.00454781], axes: [1, -2, 3], mirror: 1,
        joints: [[-4086, -13112, -3464, 29548], [0, 0, -11408, 30717], [0, 0, -6003, 32212], [37, 5, -9198, 31450], [0, 0, -15134, 29063], [0, 0, -7696, 31850], [-117, -46, -9165, 31459], [0, 0, -15230, 29013], [0, 0, -7785, 31829], [-138, -6, -8371, 31679], [0, 0, -14782, 29243], [0, 0, -7625, 31868], [-198, -123, -10219, 31132], [0, 0, -15717, 28752], [0, 0, -8080, 31755]] },
    // z302_1 round base right
    HandFit { centre: [-0.0170037, -0.0002287, 0.0348037], offset: [0.04176999, 0.02505137, 0.00722923], axes: [1, -2, 3], mirror: 1,
        joints: [[-4131, -13446, -3469, 29390], [0, 0, -10222, 31132], [0, 0, -5946, 32223], [46, 11, -9639, 31317], [0, 0, -15358, 28945], [0, 0, -7795, 31826], [-108, -41, -9749, 31283], [0, 0, -15526, 28855], [0, 0, -7921, 31795], [-147, -21, -9008, 31504], [0, 0, -15067, 29098], [0, 0, -7746, 31838], [-193, -134, -10831, 30924], [0, 0, -15943, 28627], [0, 0, -8171, 31732]] },
    // z302_2 round base left
    HandFit { centre: [-0.0275037, 0.0003011, 0.0348013], offset: [0.02962363, 0.03345884, 0.01269349], axes: [1, -2, 3], mirror: 1,
        joints: [[-7391, -2600, 2877, 31686], [0, 0, -12712, 30201], [0, 0, -14545, 29362], [-19, -69, -7572, 31880], [0, 0, -15013, 29125], [0, 0, -7984, 31780], [12, 10, -8561, 31629], [0, 0, -15133, 29063], [0, 0, -8057, 31761], [-130, 109, -8411, 31669], [0, 0, -14481, 29394], [0, 0, -7963, 31785], [-354, -38, -11392, 30721], [0, 0, -16609, 28246], [0, 0, -8794, 31565]] },
    // z302_2 round base right
    HandFit { centre: [-0.0275037, 0.0003011, 0.0348013], offset: [0.02555216, 0.03105447, 0.01556447], axes: [1, -2, 3], mirror: 1,
        joints: [[-8599, -3490, 1475, 31391], [0, 0, -13034, 30063], [0, 0, -15135, 29062], [36, -36, -8251, 31711], [0, 0, -15493, 28873], [0, 0, -8209, 31722], [4, 3, -9353, 31404], [0, 0, -16137, 28518], [0, 0, -8510, 31643], [-390, -102, -8842, 31549], [0, 0, -15797, 28708], [0, 0, -8474, 31652], [-273, -102, -11831, 30555], [0, 0, -16969, 28031], [0, 0, -8876, 31542]] },
    // z303_1 bar base left
    HandFit { centre: [-0.0379880, 0.0001587, 0.0169916], offset: [0.03832616, 0.03963807, 0.00628644], axes: [3, 2, 1], mirror: 1,
        joints: [[913, -5196, -2992, 32201], [0, 0, -14425, 29421], [0, 0, -10289, 31110], [92, 46, -7723, 31844], [0, 0, -15651, 28788], [0, 0, -8313, 31695], [-23, -159, -9178, 31455], [0, 0, -16945, 28045], [0, 0, -8974, 31514], [-1593, -1307, -8757, 31508], [0, 0, -15952, 28622], [0, 0, -8613, 31615], [2034, 1039, -9600, 31246], [0, 0, -17498, 27704], [0, 0, -9345, 31406]] },
    // z303_1 bar base right
    HandFit { centre: [-0.0379880, 0.0001587, 0.0169916], offset: [0.03750904, 0.04599812, 0.00374542], axes: [3, 2, 1], mirror: 1,
        joints: [[-597, -7058, -1957, 31932], [0, 0, -13622, 29801], [0, 0, -9943, 31222], [78, 32, -10792, 30939], [0, 0, -17721, 27562], [0, 0, -9232, 31440], [-58, -195, -10467, 31050], [0, 0, -18020, 27367], [0, 0, -9481, 31365], [-1004, -774, -8606, 31591], [0, 0, -15757, 28730], [0, 0, -8510, 31643], [1441, 764, -10341, 31050], [0, 0, -17478, 27717], [0, 0, -9306, 31418]] },
    // z303_2 bar base left
    HandFit { centre: [-0.0619880, 0.0019165, 0.0169594], offset: [0.03108604, 0.04559750, 0.00463930], axes: [3, 2, 1], mirror: 1,
        joints: [[160, -2662, -2775, 32540], [0, 0, -14125, 29566], [0, 0, -12013, 30486], [168, 185, -9196, 31449], [0, 0, -15401, 28922], [0, 0, -8285, 31702], [302, 150, -11898, 30529], [0, 0, -17539, 27678], [0, 0, -9243, 31436], [-1246, -827, -12339, 30318], [0, 0, -16029, 28579], [0, 0, -8384, 31676], [-2035, -1400, -12429, 30218], [0, 0, -16465, 28330], [0, 0, -8689, 31594]] },
    // z303_2 bar base right
    HandFit { centre: [-0.0619880, 0.0019165, 0.0169594], offset: [0.03220607, 0.03956762, 0.01222497], axes: [3, 2, 1], mirror: 1,
        joints: [[-2081, -4686, -2763, 32245], [0, 0, -12180, 30419], [0, 0, -11769, 30580], [-117, -209, -11458, 30698], [0, 0, -17417, 27755], [0, 0, -9178, 31455], [98, 56, -10967, 30877], [0, 0, -17435, 27743], [0, 0, -9131, 31469], [-803, -470, -8357, 31670], [0, 0, -13469, 29871], [0, 0, -7385, 31924], [-2505, -1444, -9047, 31360], [0, 0, -13567, 29826], [0, 0, -7331, 31936]] },
    // wrapper tear base left
    HandFit { centre: [0.066, 0.0, 0.014], offset: [0.05851250, 0.06278632, 0.01569007], axes: [3, 2, 1], mirror: 1,
        joints: [[8696, -5211, -2452, 31063], [0, 0, -818, 32757], [0, 0, -1435, 32736], [-1603, -2688, -4150, 32352], [0, 0, -17001, 28011], [0, 0, -5705, 32267], [-557, -688, -16538, 28274], [0, 0, -22357, 23955], [0, 0, -9287, 31423], [1039, 649, -13328, 29909], [0, 0, -20700, 25400], [0, 0, -12156, 30429], [-82, -207, -13694, 29768], [0, 0, -18019, 27367], [0, 0, -9465, 31370]] },
    // wrapper tear base right
    HandFit { centre: [0.066, 0.0, 0.014], offset: [0.06318459, 0.05695669, 0.01229076], axes: [3, 2, 1], mirror: 1,
        joints: [[1114, -6558, -2963, 31948], [0, 0, -2853, 32643], [0, 0, -1210, 32745], [-310, -1119, -3289, 32581], [0, 0, -17978, 27395], [0, 0, -7141, 31979], [-638, -260, -15445, 28890], [0, 0, -21620, 24622], [0, 0, -10175, 31147], [317, -140, -15064, 29097], [0, 0, -20107, 25872], [0, 0, -10283, 31112], [64, -69, -13932, 29658], [0, 0, -18297, 27182], [0, 0, -8893, 31537]] },
    // wrapper tear choc left
    HandFit { centre: [0.066, 0.0, 0.014], offset: [0.05932895, 0.06061208, 0.00750003], axes: [3, 2, 1], mirror: 1,
        joints: [[5436, -5290, -5620, 31378], [0, 0, -5730, 32262], [0, 0, -2979, 32631], [380, 210, -5866, 32235], [0, 0, -13760, 29738], [0, 0, -6369, 32142], [-898, -424, -15253, 28984], [0, 0, -21254, 24939], [0, 0, -10508, 31037], [0, 9, -15177, 29040], [0, 0, -20078, 25895], [0, 0, -10185, 31144], [-163, -58, -14179, 29540], [0, 0, -18122, 27300], [0, 0, -9379, 31396]] },
    // wrapper tear choc right
    HandFit { centre: [0.066, 0.0, 0.014], offset: [0.06008866, 0.05748687, 0.01335560], axes: [3, 2, 1], mirror: 1,
        joints: [[5112, -5776, -4684, 31500], [0, 0, -4839, 32408], [0, 0, -3151, 32615], [-1682, -364, -7613, 31824], [0, 0, -15014, 29125], [0, 0, -8839, 31552], [32, 50, -16831, 28114], [0, 0, -22166, 24132], [0, 0, -9922, 31229], [63, -243, -14906, 29179], [0, 0, -20505, 25558], [0, 0, -10346, 31091], [-26, -107, -14282, 29491], [0, 0, -18080, 27327], [0, 0, -9179, 31455]] },
    // wrapper tear log left
    HandFit { centre: [0.066, 0.0, 0.014], offset: [0.06083197, 0.05866159, 0.01193990], axes: [3, 2, 1], mirror: 1,
        joints: [[4082, -6241, -2424, 31815], [0, 0, -3243, 32606], [0, 0, -3121, 32618], [-366, -106, -4611, 32439], [0, 0, -13688, 29771], [0, 0, -6881, 32036], [-191, 10, -14588, 29340], [0, 0, -21432, 24786], [0, 0, -10507, 31037], [72, 0, -14194, 29533], [0, 0, -19501, 26332], [0, 0, -9951, 31219], [-164, -55, -13697, 29766], [0, 0, -17907, 27441], [0, 0, -9274, 31427]] },
    // wrapper tear log right
    HandFit { centre: [0.066, 0.0, 0.014], offset: [0.06225568, 0.05940143, 0.01049545], axes: [3, 2, 1], mirror: 1,
        joints: [[5541, -5778, -2508, 31675], [0, 0, -3459, 32584], [0, 0, -2845, 32643], [-449, -295, -5586, 32283], [0, 0, -12450, 30310], [0, 0, -6206, 32174], [-69, -15, -15172, 29043], [0, 0, -21867, 24403], [0, 0, -9961, 31216], [147, -206, -15099, 29080], [0, 0, -18606, 26972], [0, 0, -10203, 31138], [-27, -107, -13814, 29713], [0, 0, -17880, 27459], [0, 0, -9084, 31483]] },
    // wrapper tear whitey left
    HandFit { centre: [0.066, 0.0, 0.014], offset: [0.06043892, 0.05697142, 0.01066180], axes: [3, 2, 1], mirror: 1,
        joints: [[3273, -5549, -2498, 32030], [0, 0, -3882, 32536], [0, 0, -3416, 32588], [-635, -421, -4782, 32407], [0, 0, -13924, 29661], [0, 0, -6993, 32012], [-181, 147, -14699, 29284], [0, 0, -21369, 24840], [0, 0, -10478, 31047], [88, 147, -14389, 29438], [0, 0, -19598, 26260], [0, 0, -9849, 31252], [-56, -172, -13716, 29758], [0, 0, -17710, 27568], [0, 0, -9109, 31475]] },
    // wrapper tear whitey right
    HandFit { centre: [0.066, 0.0, 0.014], offset: [0.06381846, 0.05354387, 0.01142150], axes: [3, 2, 1], mirror: 1,
        joints: [[3964, -5996, -2576, 31865], [0, 0, -3208, 32610], [0, 0, -1374, 32738], [-261, -68, -5302, 32334], [0, 0, -14689, 29290], [0, 0, -7331, 31936], [23, 76, -14714, 29278], [0, 0, -21758, 24500], [0, 0, -10926, 30892], [227, -142, -14232, 29514], [0, 0, -19849, 26071], [0, 0, -10257, 31120], [-27, -107, -13859, 29691], [0, 0, -18020, 27367], [0, 0, -9148, 31464]] },
    // pouch tear 135 left
    HandFit { centre: [0.056, 0.0, 0.021], offset: [0.06799789, 0.05683876, 0.01051320], axes: [3, 2, 1], mirror: 1,
        joints: [[4109, -7603, -3643, 31396], [0, 0, -3913, 32533], [0, 0, -2152, 32696], [-666, -426, -6004, 32203], [0, 0, -15268, 28992], [0, 0, -7627, 31867], [-1091, -511, -15689, 28742], [0, 0, -23315, 23024], [0, 0, -11377, 30729], [-715, -366, -14631, 29308], [0, 0, -21443, 24777], [0, 0, -10797, 30937], [-163, -57, -13996, 29627], [0, 0, -18685, 26918], [0, 0, -9630, 31320]] },
    // pouch tear 135 right
    HandFit { centre: [0.056, 0.0, 0.021], offset: [0.06744559, 0.05892610, 0.01347236], axes: [3, 2, 1], mirror: 1,
        joints: [[4280, -4676, -3770, 31926], [0, 0, -4796, 32414], [0, 0, -4195, 32497], [-830, -573, -4588, 32429], [0, 0, -15398, 28924], [0, 0, -7672, 31856], [-211, 5, -14354, 29455], [0, 0, -23511, 22823], [0, 0, -11405, 30718], [101, 40, -14773, 29248], [0, 0, -21588, 24651], [0, 0, -10844, 30920], [-163, -57, -13937, 29655], [0, 0, -18816, 26826], [0, 0, -9677, 31306]] },
    // pouch tear 146 left
    HandFit { centre: [0.056, 0.0, 0.021], offset: [0.07387548, 0.05034824, 0.00950985], axes: [3, 2, 1], mirror: 1,
        joints: [[2109, -10602, -3542, 30729], [0, 0, -474, 32764], [0, 0, -205, 32766], [-1574, -1620, -10352, 31007], [0, 0, -11349, 30739], [0, 0, -5948, 32223], [-838, 84, -16638, 28216], [0, 0, -23787, 22536], [0, 0, -11867, 30543], [-1627, -1093, -7695, 31790], [0, 0, -21269, 24926], [0, 0, -12007, 30488], [-168, -40, -10857, 30915], [0, 0, -19064, 26650], [0, 0, -9978, 31211]] },
    // pouch tear 146 right
    HandFit { centre: [0.056, 0.0, 0.021], offset: [0.06321000, 0.06587489, 0.02397548], axes: [3, 2, 1], mirror: 1,
        joints: [[4183, -4077, -1302, 32216], [0, 0, -3475, 32582], [0, 0, -5311, 32334], [-1571, -1342, -526, 32698], [0, 0, -15030, 29117], [0, 0, -7836, 31816], [-87, 44, -10499, 31039], [0, 0, -22776, 23557], [0, 0, -12534, 30275], [3198, 4264, -6119, 31746], [0, 0, -14919, 29174], [0, 0, -9063, 31489], [-168, 39, -8958, 31518], [0, 0, -16204, 28480], [0, 0, -8738, 31581]] },
    // Sour Planet pouch base left
    HandFit { centre: [-0.068, 0.0, 0.021], offset: [0.04113657, 0.06122357, -0.00046162], axes: [2, -3, 1], mirror: 1,
        joints: [[2359, -7616, -8189, 30709], [0, 0, -3276, 32603], [0, 0, -3540, 32575], [153, 259, 813, 32756], [0, 0, -5981, 32217], [0, 0, -3335, 32597], [-3, -10, 172, 32767], [0, 0, -6266, 32162], [0, 0, -3500, 32579], [-29, -94, 236, 32766], [0, 0, -6204, 32174], [0, 0, -3512, 32578], [-52, -55, -343, 32765], [0, 0, -6539, 32108], [0, 0, -3680, 32560]] },
    // Sour Planet pouch base right
    HandFit { centre: [-0.068, 0.0, 0.021], offset: [0.04137977, 0.06254596, -0.00144453], axes: [2, -3, 1], mirror: 1,
        joints: [[2277, -7435, -8201, 30756], [0, 0, -3757, 32551], [0, 0, -4372, 32474], [133, 191, 855, 32755], [0, 0, -6084, 32197], [0, 0, -3389, 32591], [-3, -9, 229, 32766], [0, 0, -6272, 32161], [0, 0, -3508, 32579], [-35, -116, 250, 32766], [0, 0, -6235, 32168], [0, 0, -3527, 32577], [-43, -33, -392, 32765], [0, 0, -6576, 32100], [0, 0, -3686, 32559]] },
    // Moonchies pouch base left
    HandFit { centre: [-0.046, 0.0, 0.014], offset: [0.02355330, 0.06119903, -0.01000600], axes: [2, -3, 1], mirror: 1,
        joints: [[7670, -5727, -6528, 30650], [0, 0, -9525, 31352], [0, 0, -2834, 32644], [279, -117, -652, 32759], [0, 0, -1319, 32740], [0, 0, -869, 32755], [82, -427, -2821, 32642], [0, 0, 776, 32758], [0, 0, -107, 32767], [-147, -377, -68, 32764], [0, 0, -3616, 32567], [0, 0, -2449, 32675], [-17, 13, 288, 32766], [0, 0, -5009, 32382], [0, 0, -3082, 32622]] },
    // Moonchies pouch base right
    HandFit { centre: [-0.046, 0.0, 0.014], offset: [0.02154658, 0.06148724, -0.00076592], axes: [2, -3, 1], mirror: 1,
        joints: [[7698, -5733, -7527, 30412], [0, 0, -9974, 31212], [0, 0, -2169, 32695], [415, 288, 608, 32757], [0, 0, -2466, 32674], [0, 0, -1495, 32733], [47, 1472, -2183, 32661], [0, 0, 423, 32764], [0, 0, -156, 32767], [79, -244, -533, 32762], [0, 0, -2449, 32675], [0, 0, -848, 32756], [-75, -204, -661, 32760], [0, 0, -5125, 32364], [0, 0, -3035, 32626]] },
    // Termite gummy pinch at the opening of the pouch base left
    HandFit { centre: [0.0, 0.0, -0.010], offset: [0.05019027, 0.05307436, 0.02928273], axes: [3, 2, 1], mirror: 1,
        joints: [[5213, -3204, -2644, 32082], [0, 0, -3851, 32540], [0, 0, -2865, 32641], [574, 338, -8055, 31755], [0, 0, -14794, 29237], [0, 0, -7595, 31875], [377, 107, -9727, 31288], [0, 0, -14851, 29208], [0, 0, -7868, 31808], [158, 104, -11990, 30494], [0, 0, -16086, 28547], [0, 0, -8390, 31675], [-162, -46, -12741, 30188], [0, 0, -16215, 28474], [0, 0, -8455, 31657]] },
    // Termite gummy pinch at the opening of the pouch base right
    HandFit { centre: [0.0, 0.0, -0.010], offset: [0.05009870, 0.05304796, 0.02944180], axes: [3, 2, 1], mirror: 1,
        joints: [[5172, -3533, -2879, 32034], [0, 0, -3964, 32526], [0, 0, -2868, 32641], [583, 342, -8025, 31762], [0, 0, -14815, 29227], [0, 0, -7616, 31870], [373, 112, -9717, 31291], [0, 0, -14917, 29175], [0, 0, -7877, 31806], [158, 104, -11988, 30495], [0, 0, -16091, 28544], [0, 0, -8392, 31674], [-162, -46, -12741, 30188], [0, 0, -16217, 28472], [0, 0, -8456, 31657]] },
    // Burrito package base left
    HandFit { centre: [0.063, 0.0, 0.018], offset: [0.05765951, 0.07243123, 0.00550858], axes: [3, 2, 1], mirror: 1,
        joints: [[4766, -4616, -4427, 31781], [0, 0, -4802, 32413], [0, 0, -3504, 32579], [-459, -1696, -6973, 31968], [0, 0, -15944, 28626], [0, 0, -6594, 32097], [327, 296, -15503, 28864], [0, 0, -21088, 25079], [0, 0, -10475, 31048], [262, 274, -15257, 28996], [0, 0, -18851, 26801], [0, 0, -9618, 31324], [-163, -58, -14186, 29536], [0, 0, -17638, 27615], [0, 0, -9144, 31465]] },
    // Burrito package base right
    HandFit { centre: [0.063, 0.0, 0.018], offset: [0.05990276, 0.05731816, 0.01112496], axes: [3, 2, 1], mirror: 1,
        joints: [[4826, -4887, -3924, 31798], [0, 0, -2786, 32648], [0, 0, -1673, 32724], [-822, -597, -6728, 32053], [0, 0, -14417, 29425], [0, 0, -7200, 31966], [135, -121, -17332, 27807], [0, 0, -22902, 23434], [0, 0, -10626, 30996], [168, 920, -15189, 29019], [0, 0, -21312, 24889], [0, 0, -9079, 31484], [-163, -58, -14191, 29534], [0, 0, -17745, 27546], [0, 0, -9190, 31452]] },
    // Burrito package base left
    HandFit { centre: [-0.062, 0.0, 0.018], offset: [0.02539292, 0.05339547, -0.00391760], axes: [2, -3, 1], mirror: 1,
        joints: [[-1515, -753, -4690, 32386], [0, 0, -1510, 32732], [0, 0, -4908, 32397], [-958, -1313, -2455, 32634], [0, 0, -4832, 32409], [0, 0, -6571, 32101], [879, 567, 973, 32736], [0, 0, -3604, 32568], [0, 0, -2628, 32661], [-658, 292, 836, 32748], [0, 0, -5910, 32230], [0, 0, -3175, 32613], [-542, 149, -3219, 32604], [0, 0, -10854, 30917], [0, 0, -6347, 32146]] },
    // Burrito package base right
    HandFit { centre: [-0.062, 0.0, 0.018], offset: [0.02524164, 0.04771420, -0.00348309], axes: [2, -3, 1], mirror: 1,
        joints: [[4024, -2522, -3439, 32238], [0, 0, -10891, 30904], [0, 0, -6983, 32014], [-2538, -1523, -3376, 32458], [0, 0, -6431, 32130], [0, 0, -6883, 32036], [493, 1495, -443, 32726], [0, 0, -1324, 32740], [0, 0, -2436, 32676], [-406, 375, -160, 32762], [0, 0, -4985, 32386], [0, 0, -2822, 32645], [330, -1180, -4391, 32448], [0, 0, -8434, 31663], [0, 0, -5277, 32339]] },
    // Hot Roddy cap base left
    HandFit { centre: [-0.0342500, 0.0010500, 0.0003000], offset: [0.04686185, 0.05189530, 0.02030467], axes: [-2, 3, 1], mirror: 0,
        joints: [[5108, -3079, -4917, 31842], [0, 0, -4903, 32398], [0, 0, -3181, 32612], [27, 47, -7822, 31820], [0, 0, -15018, 29123], [0, 0, -7610, 31871], [315, 60, -10912, 30895], [0, 0, -16122, 28526], [0, 0, -8235, 31715], [93, 62, -12328, 30359], [0, 0, -16530, 28292], [0, 0, -8599, 31619], [-291, -107, -13035, 30061], [0, 0, -16588, 28258], [0, 0, -8641, 31607]] },
    // Hot Roddy cap base right
    HandFit { centre: [-0.0342500, 0.0010500, 0.0003000], offset: [0.04693316, 0.05183837, 0.02076403], axes: [-2, 3, 1], mirror: 0,
        joints: [[5161, -2967, -4983, 31834], [0, 0, -4978, 32387], [0, 0, -3181, 32612], [72, 23, -7888, 31803], [0, 0, -15003, 29131], [0, 0, -7586, 31877], [315, 60, -10932, 30888], [0, 0, -16144, 28514], [0, 0, -8249, 31712], [93, 62, -12351, 30350], [0, 0, -16547, 28282], [0, 0, -8608, 31616], [-291, -107, -13055, 30053], [0, 0, -16600, 28251], [0, 0, -8647, 31605]] },
    // Soop tear end base left
    HandFit { centre: [0.0580000, 0.0000000, -0.1285000], offset: [0.04790352, 0.05261478, 0.01933506], axes: [2, 1, 3], mirror: 0,
        joints: [[4971, -2543, -3182, 32131], [0, 0, -4897, 32399], [0, 0, -3842, 32541], [-784, -554, -8750, 31562], [0, 0, -14559, 29355], [0, 0, -7532, 31890], [1165, 775, -10243, 31093], [0, 0, -15866, 28670], [0, 0, -8117, 31746], [308, 196, -12212, 30404], [0, 0, -16442, 28343], [0, 0, -8604, 31617], [-1, 33, -12853, 30141], [0, 0, -16674, 28207], [0, 0, -8720, 31585]] },
    // Soop tear end base right
    HandFit { centre: [0.0580000, 0.0000000, -0.1285000], offset: [0.04717368, 0.05120651, 0.02271933], axes: [2, 1, 3], mirror: 0,
        joints: [[5090, -3096, -4384, 31921], [0, 0, -4503, 32456], [0, 0, -3012, 32628], [-38, -26, -8550, 31632], [0, 0, -15428, 28908], [0, 0, -7942, 31790], [625, 426, -10199, 31130], [0, 0, -15499, 28870], [0, 0, -8423, 31666], [309, 195, -12107, 30446], [0, 0, -16527, 28294], [0, 0, -8644, 31606], [-1, 33, -12805, 30161], [0, 0, -16712, 28185], [0, 0, -8738, 31580]] },
    // SynthSnack tear end base left
    HandFit { centre: [0.0688000, 0.0000000, -0.1514000], offset: [0.05000848, 0.05672580, 0.02101615], axes: [2, 1, 3], mirror: 0,
        joints: [[6660, -4171, -4244, 31526], [0, 0, -5156, 32359], [0, 0, -4978, 32387], [159, 761, -9360, 31392], [0, 0, -14520, 29374], [0, 0, -6010, 32211], [424, 725, -10719, 30953], [0, 0, -15367, 28940], [0, 0, -7917, 31796], [308, 196, -12228, 30398], [0, 0, -16633, 28231], [0, 0, -8690, 31594], [-1, 33, -12857, 30139], [0, 0, -16755, 28159], [0, 0, -8757, 31575]] },
    // SynthSnack tear end base right
    HandFit { centre: [0.0688000, 0.0000000, -0.1514000], offset: [0.04657106, 0.05340824, 0.02185290], axes: [2, 1, 3], mirror: 0,
        joints: [[5162, -2773, -4400, 31937], [0, 0, -4542, 32451], [0, 0, -3093, 32621], [-47, -20, -9013, 31503], [0, 0, -15670, 28777], [0, 0, -8016, 31771], [711, -99, -11067, 30833], [0, 0, -15254, 29000], [0, 0, -8019, 31771], [308, 197, -12252, 30388], [0, 0, -16623, 28237], [0, 0, -8685, 31595], [-1, 33, -12867, 30135], [0, 0, -16751, 28162], [0, 0, -8755, 31576]] },
];

// Six-degree steps about the grip axis, relative to the calibrated pose.
// Each bit marks a turn with finger support and clearance for both the
// sealed item and its later meshes. Bit zero always retains the reference.
fn allowed_turns(id:u16, side:usize) -> u64 {
    let pair = match id {
        63 => [0x000000000000001u64, 0x400000000000001u64],
        64 => [0x000200040008001u64, 0x000000040000001u64],
        65 | 70 | 72 | 73 | 74 | 75 | 76 | 77 | 100 | 103 | 109 | 112 => [0xfffffffffffffffu64, 0xfffffffffffffffu64],
        113 | 114 | 117 | 119 | 120 | 121 | 122 | 123 | 124 | 158 | 159 | 161 => [0xfffffffffffffffu64, 0xfffffffffffffffu64],
        162 | 164 | 165 | 166 | 167 | 168 | 169 | 170 | 171 | 192 | 195 | 196 => [0xfffffffffffffffu64, 0xfffffffffffffffu64],
        204 | 215 | 97 | 187 | 188 | 220 | 223 | 224 | 225 => [0xfffffffffffffffu64, 0xfffffffffffffffu64],
        67 => [0xd5ffabff57feaffu64, 0x4aaa95552aaa555u64],
        68 => [0xe00000000000003u64, 0x80000000000000fu64],
        69 => [0xffffc0000001fffu64, 0xfff00000007ffffu64],
        78 | 79 | 151 | 208 | 214 => [0x000200040008001u64, 0x000200040008001u64],
        104 => [0xeabfd57faaff55fu64, 0x02aa05540aa8155u64],
        105 | 106 => [0xfffe00000007fffu64, 0x75ec0000000aea7u64],
        107 => [0xf40a800000001ffu64, 0xff000000007ffffu64],
        108 => [0xa900000000002b5u64, 0x5a800000000016bu64],
        152 | 126 => [0x000000040000001u64, 0x000000040000001u64],
        154 | 216 => [0xffff00000007fffu64, 0xfffc0000001ffffu64],
        160 => [0xf001c7ff001ffffu64, 0xf00000000000007u64],
        194 => [0xffe0700007fffffu64, 0xfffe000000fffffu64],
        207 => [0xfd7ffafff5ffebfu64, 0xfffffffffffffffu64],
        210 => [0xffffc000000ffffu64, 0xfffe0000007ffffu64],
        211 => [0xffffc000003ffffu64, 0xffff8000007ffffu64],
        410 => [0x3b20000000017cbu64, 0x110000000000001u64],
        411 => [0x220000000000101u64, 0x110000000000001u64],
        412 => [0x102220444088811u64, 0x112222444488891u64],
        413 => [0x332200000000111u64, 0x110000000000001u64],
        432 => [0x000000000000013u64, 0x000000000000009u64],
        433 => [0x332200000000111u64, 0x100000000000001u64],
        434 => [0x332200000001111u64, 0x110000000000001u64],
        205 => [0x4aaa95552aaa555u64, 0x554aaa95552aaa5u64],
        219 => [0x800601f003d8001u64, 0xf801f0060000001u64],
        _ => [1,1],
    };
    pair[side]
}
