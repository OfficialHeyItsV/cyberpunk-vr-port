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
fn hand_fit(model:&Model, part:u64, bites:u8)->Option<&'static HandFit> {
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
    HAND_FITS.get(index)
}
static HAND_FITS: [HandFit; 435] = [
    // 001 wrap
    HandFit { centre: [0.0000000, -0.0010000, 0.0260000], offset: [0.0314925, 0.0246434, 0.0182896], axes: [1, -2, 3], mirror: 0,
        joints: [[6378, -2831, 7145, 31208], [0, 0, -13572, 29824], [0, 0, -11824, 30559], [-279, -114, -12091, 30453], [0, 0, -18485, 27055], [0, 0, -9703, 31297], [352, 153, -12475, 30297], [0, 0, -18928, 26747], [0, 0, -9994, 31206], [181, 124, -11176, 30801], [0, 0, -18020, 27367], [0, 0, -9598, 31330], [-99, 2, -10769, 30947], [0, 0, -17861, 27471], [0, 0, -9531, 31350]] },
    // 002 wrap
    HandFit { centre: [0.0000000, 0.0220000, -0.0300000], offset: [0.0480919, 0.0373152, 0.0109588], axes: [-1, 2, 3], mirror: 0,
        joints: [[-1901, -12015, -494, 30421], [0, 0, -13588, 29817], [0, 0, -8748, 31578], [260, 216, -5119, 32363], [0, 0, -15258, 28998], [0, 0, -7818, 31821], [147, 104, -5693, 32268], [0, 0, -15879, 28662], [0, 0, -8344, 31687], [-1488, -964, -3424, 32539], [0, 0, -15832, 28689], [0, 0, -8553, 31631], [-718, -228, -8269, 31697], [0, 0, -21510, 24718], [0, 0, -11848, 30550]] },
    // 059 pack
    HandFit { centre: [0.0325996, 0.0000000, -0.0909900], offset: [0.0255711, 0.0338327, 0.0016071], axes: [-2, -1, 3], mirror: 1,
        joints: [[10601, -9798, -4405, 29084], [0, 0, -13572, 29824], [0, 0, -4993, 32384], [261, 261, 183, 32764], [0, 0, -6699, 32075], [0, 0, -3669, 32561], [-5, -5, -1468, 32734], [0, 0, -7200, 31966], [0, 0, -3853, 32540], [-97, -148, -604, 32761], [0, 0, -6664, 32082], [0, 0, -3695, 32558], [-71, -74, -1039, 32750], [0, 0, -6904, 32031], [0, 0, -3839, 32541]] },
    // 060 pack
    HandFit { centre: [-0.0383742, 0.0000000, -0.0969000], offset: [0.0352528, 0.0383421, 0.0013526], axes: [2, 1, 3], mirror: 1,
        joints: [[1880, -6706, -8371, 30905], [0, 0, -3869, 32538], [0, 0, -4385, 32472], [141, 210, 1179, 32745], [0, 0, -5899, 32232], [0, 0, -3327, 32598], [-2, -4, 15, 32767], [0, 0, -6370, 32142], [0, 0, -3549, 32574], [-42, -129, 568, 32762], [0, 0, -6071, 32200], [0, 0, -3470, 32583], [-43, -33, -317, 32765], [0, 0, -6511, 32114], [0, 0, -3680, 32560]] },
    // 061 bar
    HandFit { centre: [-0.0126400, 0.0000700, 0.0116200], offset: [0.0340853, 0.0352885, 0.0019512], axes: [3, 2, 1], mirror: 1,
        joints: [[-2159, -6117, 1308, 32092], [0, 0, -13588, 29817], [0, 0, -15130, 29065], [-129, -54, -10023, 31196], [0, 0, -16074, 28553], [0, 0, -8428, 31665], [-96, -104, -10020, 31197], [0, 0, -17244, 27862], [0, 0, -9160, 31461], [-1284, -614, -7495, 31867], [0, 0, -16659, 28216], [0, 0, -8977, 31513], [-1585, -403, -10805, 30891], [0, 0, -22909, 23428], [0, 0, -12638, 30232]] },
    // 062 pack
    HandFit { centre: [-0.0593552, -0.0002900, -0.0803300], offset: [0.0280099, 0.0373557, 0.0001025], axes: [2, 1, 3], mirror: 1,
        joints: [[4935, -6002, -6216, 31220], [0, 0, -9267, 31429], [0, 0, -3991, 32523], [272, 244, 1614, 32725], [0, 0, -5829, 32244], [0, 0, -3256, 32605], [-4, -18, 849, 32756], [0, 0, -6021, 32209], [0, 0, -3389, 32591], [-78, -141, 816, 32756], [0, 0, -5994, 32214], [0, 0, -3437, 32586], [0, 2, -876, 32755], [0, 0, -6861, 32041], [0, 0, -3837, 32542]] },
    // 063 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1304600], offset: [0.0661832, 0.0355355, -0.0047204], axes: [1, -2, 3], mirror: 1,
        joints: [[-3587, -14004, -3786, 29161], [0, 0, -8621, 31613], [0, 0, -5573, 32290], [-5, -8, -7382, 31925], [0, 0, -12298, 30371], [0, 0, -6050, 32204], [152, 118, -8035, 31766], [0, 0, -12673, 30217], [0, 0, -6290, 32158], [-24, -20, -6639, 32087], [0, 0, -11855, 30547], [0, 0, -5926, 32227], [-207, -181, -5696, 32267], [0, 0, -11359, 30735], [0, 0, -5738, 32261]] },
    // 064 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1272700], offset: [0.0661875, 0.0476445, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-1985, -12984, -1799, 29965], [0, 0, -11636, 30631], [0, 0, -6249, 32166], [-3, -16, -4860, 32405], [0, 0, -10808, 30933], [0, 0, -5511, 32300], [127, 60, -6058, 32202], [0, 0, -11696, 30609], [0, 0, -5874, 32236], [-223, -242, -3762, 32549], [0, 0, -10467, 31050], [0, 0, -5435, 32313], [-409, -408, -2764, 32645], [0, 0, -10106, 31170], [0, 0, -5289, 32337]] },
    // 065 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1096300], offset: [0.0654498, 0.0394115, -0.0045557], axes: [1, -2, 3], mirror: 1,
        joints: [[-3353, -13822, -3913, 29259], [0, 0, -8492, 31647], [0, 0, -5287, 32338], [74, 56, -6744, 32065], [0, 0, -11814, 30563], [0, 0, -5897, 32232], [111, 91, -7510, 31895], [0, 0, -12131, 30439], [0, 0, -5991, 32215], [-67, -58, -6064, 32201], [0, 0, -11260, 30772], [0, 0, -5625, 32281], [-329, -284, -5088, 32367], [0, 0, -10678, 30978], [0, 0, -5396, 32320]] },
    // 066 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1180600], offset: [0.0654625, 0.0454597, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3233, -13088, -2866, 29728], [0, 0, -10309, 31103], [0, 0, -7271, 31950], [75, 64, -5258, 32342], [0, 0, -11087, 30834], [0, 0, -5544, 32295], [88, 75, -6283, 32159], [0, 0, -11566, 30658], [0, 0, -5754, 32258], [-168, -164, -4512, 32454], [0, 0, -10485, 31044], [0, 0, -5346, 32328], [-403, -413, -3453, 32579], [0, 0, -10060, 31185], [0, 0, -5199, 32352]] },
    // 067 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1323700], offset: [0.0660307, 0.0394972, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3653, -13909, -3254, 29262], [0, 0, -9735, 31287], [0, 0, -5290, 32337], [19, 15, -6662, 32083], [0, 0, -11751, 30587], [0, 0, -5770, 32255], [102, 83, -7418, 31916], [0, 0, -12131, 30439], [0, 0, -5966, 32219], [-48, -41, -5992, 32214], [0, 0, -11282, 30764], [0, 0, -5637, 32278], [-293, -261, -5004, 32380], [0, 0, -10724, 30963], [0, 0, -5416, 32316]] },
    // 068 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1306400], offset: [0.0667832, 0.0385955, -0.0012587], axes: [1, -2, 3], mirror: 1,
        joints: [[-4049, -13882, -3520, 29192], [0, 0, -9622, 31322], [0, 0, -5254, 32343], [31, 28, -6780, 32058], [0, 0, -11861, 30545], [0, 0, -5822, 32246], [104, 87, -7536, 31888], [0, 0, -12198, 30412], [0, 0, -5998, 32213], [-53, -45, -6164, 32182], [0, 0, -11343, 30741], [0, 0, -5667, 32273], [-269, -258, -5269, 32338], [0, 0, -10813, 30931], [0, 0, -5469, 32307]] },
    // 069 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0840000], offset: [0.0554614, 0.0346944, 0.0001037], axes: [1, -2, 3], mirror: 1,
        joints: [[-3305, -12075, -2652, 30165], [0, 0, -11800, 30569], [0, 0, -5692, 32269], [61, 49, -8036, 31766], [0, 0, -14092, 29582], [0, 0, -7116, 31985], [83, 54, -8716, 31586], [0, 0, -14394, 29436], [0, 0, -7278, 31948], [-134, -94, -7223, 31961], [0, 0, -13483, 29865], [0, 0, -6925, 32027], [-545, -383, -6168, 32174], [0, 0, -12892, 30124], [0, 0, -6681, 32079]] },
    // 070 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0926900], offset: [0.0659215, 0.0385869, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3892, -13825, -3441, 29250], [0, 0, -9603, 31328], [0, 0, -5332, 32330], [17, 13, -6905, 32031], [0, 0, -11920, 30522], [0, 0, -5851, 32240], [102, 81, -7625, 31867], [0, 0, -12290, 30375], [0, 0, -6048, 32204], [-57, -51, -6200, 32175], [0, 0, -11461, 30697], [0, 0, -5741, 32260], [-256, -225, -5269, 32339], [0, 0, -10906, 30899], [0, 0, -5510, 32300]] },
    // 071 pack
    HandFit { centre: [-0.0499995, 0.0000000, -0.0713800], offset: [0.0306478, 0.0389917, 0.0118431], axes: [2, 1, 3], mirror: 1,
        joints: [[314, -4600, -7626, 31532], [0, 0, -5878, 32235], [0, 0, -6185, 32178], [268, 222, 1559, 32728], [0, 0, -5721, 32264], [0, 0, -3232, 32607], [-4, -17, 826, 32757], [0, 0, -5978, 32217], [0, 0, -3377, 32592], [-94, -164, 817, 32756], [0, 0, -5999, 32213], [0, 0, -3446, 32585], [-57, -162, -1453, 32734], [0, 0, -7204, 31965], [0, 0, -3993, 32523]] },
    // 072 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0958700], offset: [0.0619053, 0.0363535, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-4067, -13116, -2920, 29607], [0, 0, -10985, 30871], [0, 0, -5329, 32331], [32, 37, -7466, 31905], [0, 0, -12842, 30146], [0, 0, -6367, 32142], [99, 73, -8170, 31732], [0, 0, -13121, 30025], [0, 0, -6510, 32114], [-73, -58, -6723, 32070], [0, 0, -12256, 30389], [0, 0, -6181, 32179], [-353, -281, -5775, 32251], [0, 0, -11708, 30604], [0, 0, -5960, 32220]] },
    // 073 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0833800], offset: [0.0619053, 0.0363535, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-4067, -13116, -2920, 29607], [0, 0, -10985, 30871], [0, 0, -5329, 32331], [32, 37, -7466, 31905], [0, 0, -12842, 30146], [0, 0, -6367, 32142], [99, 73, -8170, 31732], [0, 0, -13121, 30025], [0, 0, -6510, 32114], [-73, -58, -6723, 32070], [0, 0, -12256, 30389], [0, 0, -6181, 32179], [-353, -281, -5775, 32251], [0, 0, -11708, 30604], [0, 0, -5960, 32220]] },
    // 074 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0958700], offset: [0.0619053, 0.0363535, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-4067, -13116, -2920, 29607], [0, 0, -10985, 30871], [0, 0, -5329, 32331], [32, 37, -7466, 31905], [0, 0, -12842, 30146], [0, 0, -6367, 32142], [99, 73, -8170, 31732], [0, 0, -13121, 30025], [0, 0, -6510, 32114], [-73, -58, -6723, 32070], [0, 0, -12256, 30389], [0, 0, -6181, 32179], [-353, -281, -5775, 32251], [0, 0, -11708, 30604], [0, 0, -5960, 32220]] },
    // 075 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0653200], offset: [0.0664093, 0.0366831, 0.0008134], axes: [1, -2, 3], mirror: 1,
        joints: [[-3074, -13904, -4673, 29139], [0, 0, -6901, 32032], [0, 0, -5221, 32348], [-1, -13, -7523, 31892], [0, 0, -12357, 30348], [0, 0, -6053, 32203], [-30, -22, -8646, 31606], [0, 0, -13049, 30057], [0, 0, -6377, 32141], [-25, -17, -7631, 31866], [0, 0, -12409, 30326], [0, 0, -6155, 32184], [142, 93, -7873, 31807], [0, 0, -12483, 30296], [0, 0, -6221, 32171]] },
    // 076 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0653200], offset: [0.0635579, 0.0365695, 0.0002081], axes: [1, -2, 3], mirror: 1,
        joints: [[-2733, -13473, -4640, 29379], [0, 0, -7040, 32002], [0, 0, -5532, 32297], [-32, -4, -7739, 31840], [0, 0, -12562, 30263], [0, 0, -6155, 32184], [-32, -23, -8856, 31548], [0, 0, -13248, 29970], [0, 0, -6475, 32121], [-7, -2, -7728, 31843], [0, 0, -12562, 30264], [0, 0, -6244, 32167], [122, 80, -7874, 31807], [0, 0, -12576, 30258], [0, 0, -6277, 32160]] },
    // 077 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0653200], offset: [0.0664093, 0.0366831, 0.0008134], axes: [1, -2, 3], mirror: 1,
        joints: [[-3074, -13904, -4673, 29139], [0, 0, -6901, 32032], [0, 0, -5221, 32348], [-1, -13, -7523, 31892], [0, 0, -12357, 30348], [0, 0, -6053, 32203], [-30, -22, -8646, 31606], [0, 0, -13049, 30057], [0, 0, -6377, 32141], [-25, -17, -7631, 31866], [0, 0, -12409, 30326], [0, 0, -6155, 32184], [142, 93, -7873, 31807], [0, 0, -12483, 30296], [0, 0, -6221, 32171]] },
    // 078 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1010000], offset: [0.0669221, 0.0329438, -0.0105826], axes: [1, -2, 3], mirror: 1,
        joints: [[-3600, -15226, -1757, 28737], [0, 0, -10487, 31043], [0, 0, -8042, 31765], [70, 74, -8268, 31707], [0, 0, -12303, 30370], [0, 0, -5978, 32217], [534, 557, -7757, 31826], [0, 0, -11983, 30497], [0, 0, -5812, 32247], [-238, -335, -4222, 32491], [0, 0, -9986, 31208], [0, 0, -5119, 32365], [-1272, -1713, -1364, 32669], [0, 0, -8305, 31697], [0, 0, -4374, 32474]] },
    // 079 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1010000], offset: [0.0669221, 0.0329438, -0.0105826], axes: [1, -2, 3], mirror: 1,
        joints: [[-3600, -15226, -1757, 28737], [0, 0, -10487, 31043], [0, 0, -8042, 31765], [70, 74, -8268, 31707], [0, 0, -12303, 30370], [0, 0, -5978, 32217], [534, 557, -7757, 31826], [0, 0, -11983, 30497], [0, 0, -5812, 32247], [-238, -335, -4222, 32491], [0, 0, -9986, 31208], [0, 0, -5119, 32365], [-1272, -1713, -1364, 32669], [0, 0, -8305, 31697], [0, 0, -4374, 32474]] },
    // 080 round
    HandFit { centre: [-0.0002500, 0.0001000, 0.0339100], offset: [0.0488604, 0.0251287, 0.0050599], axes: [1, -2, 3], mirror: 1,
        joints: [[-3488, -12201, -3919, 29955], [0, 0, -10385, 31078], [0, 0, -5633, 32279], [69, 47, -10066, 31183], [0, 0, -15281, 28986], [0, 0, -7682, 31854], [39, 28, -10170, 31149], [0, 0, -15350, 28949], [0, 0, -7739, 31840], [110, 63, -9327, 31411], [0, 0, -14730, 29270], [0, 0, -7497, 31898], [-124, -103, -10657, 30985], [0, 0, -15401, 28922], [0, 0, -7832, 31817]] },
    // 081 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0052600], offset: [0.0307031, 0.0381219, -0.0222038], axes: [3, 2, 1], mirror: 0,
        joints: [[573, 241, 7800, 31819], [0, 0, -2100, 32700], [0, 0, -1635, 32726], [68, -590, -3959, 32522], [0, 0, -6183, 32178], [0, 0, -2874, 32641], [-226, -536, -6056, 32197], [0, 0, -7214, 31963], [0, 0, -3137, 32616], [-57, 185, -5269, 32340], [0, 0, -6884, 32036], [0, 0, -3093, 32621], [-43, 966, -4126, 32492], [0, 0, -6364, 32143], [0, 0, -3005, 32629]] },
    // 082 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0056500], offset: [0.0310064, 0.0380830, -0.0218052], axes: [3, 2, 1], mirror: 0,
        joints: [[660, 193, 8043, 31757], [0, 0, -2020, 32705], [0, 0, -1605, 32728], [67, -589, -3946, 32523], [0, 0, -6183, 32178], [0, 0, -2875, 32641], [-227, -539, -6072, 32194], [0, 0, -7226, 31960], [0, 0, -3140, 32616], [-57, 184, -5287, 32337], [0, 0, -6898, 32033], [0, 0, -3097, 32620], [-47, 960, -4139, 32490], [0, 0, -6379, 32140], [0, 0, -3011, 32628]] },
    // 083 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0052900], offset: [0.0303644, 0.0389987, -0.0214565], axes: [3, 2, 1], mirror: 0,
        joints: [[643, -152, 8651, 31598], [0, 0, -2082, 32701], [0, 0, -1616, 32727], [55, -608, -3988, 32518], [0, 0, -6200, 32175], [0, 0, -2880, 32640], [-224, -526, -5990, 32210], [0, 0, -7176, 31972], [0, 0, -3124, 32618], [-56, 186, -5185, 32354], [0, 0, -6830, 32047], [0, 0, -3071, 32623], [-66, 926, -4019, 32506], [0, 0, -6291, 32157], [0, 0, -2974, 32632]] },
    // 084 bar
    HandFit { centre: [-0.0134800, 0.0012900, 0.0210000], offset: [0.0470008, 0.0361248, 0.0020036], axes: [3, 2, 1], mirror: 1,
        joints: [[-1768, -10643, -2081, 30870], [0, 0, -12686, 30212], [0, 0, -8819, 31558], [75, 50, -8531, 31637], [0, 0, -15030, 29117], [0, 0, -7762, 31834], [50, 29, -9303, 31419], [0, 0, -15551, 28842], [0, 0, -8043, 31764], [-174, -116, -7654, 31860], [0, 0, -14543, 29363], [0, 0, -7654, 31860], [-653, -416, -6520, 32102], [0, 0, -13744, 29745], [0, 0, -7250, 31955]] },
    // 085 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.0223512, 0.0380353, -0.0114258], axes: [2, -3, 1], mirror: 0,
        joints: [[2500, -5790, 4010, 31903], [0, 0, -2351, 32683], [0, 0, -1450, 32735], [166, -447, -5502, 32298], [0, 0, -7334, 31936], [0, 0, -3430, 32587], [35, 155, -5111, 32366], [0, 0, -7033, 32003], [0, 0, -3237, 32607], [-20, 270, -3608, 32567], [0, 0, -6257, 32164], [0, 0, -2974, 32632], [-50, 887, -2872, 32629], [0, 0, -5905, 32231], [0, 0, -2884, 32640]] },
    // 086 bar
    HandFit { centre: [-0.0320000, -0.0000000, 0.0107400], offset: [0.0428584, 0.0338610, -0.0180854], axes: [-2, 3, 1], mirror: 2,
        joints: [[-3838, -6686, -2994, 31706], [0, 0, -13581, 29820], [0, 0, -15130, 29065], [-2139, -1744, -9608, 31205], [0, 0, -14862, 29203], [0, 0, -7965, 31784], [-297, -213, -7730, 31840], [0, 0, -13662, 29783], [0, 0, -7441, 31911], [-1466, -1011, -5438, 32263], [0, 0, -12999, 30078], [0, 0, -7372, 31927], [-1361, -304, -8476, 31621], [0, 0, -19616, 26247], [0, 0, -11144, 30814]] },
    // 087 bar
    HandFit { centre: [-0.0320000, -0.0000000, 0.0107400], offset: [0.0428584, 0.0338610, -0.0180854], axes: [-2, 3, 1], mirror: 2,
        joints: [[-3838, -6686, -2994, 31706], [0, 0, -13581, 29820], [0, 0, -15130, 29065], [-2139, -1744, -9608, 31205], [0, 0, -14862, 29203], [0, 0, -7965, 31784], [-297, -213, -7730, 31840], [0, 0, -13662, 29783], [0, 0, -7441, 31911], [-1466, -1011, -5438, 32263], [0, 0, -12999, 30078], [0, 0, -7372, 31927], [-1361, -304, -8476, 31621], [0, 0, -19616, 26247], [0, 0, -11144, 30814]] },
    // 088 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.0319513, 0.0302164, -0.0008044], axes: [2, -3, 1], mirror: 0,
        joints: [[962, 1144, 5917, 32194], [0, 0, -3492, 32580], [0, 0, -1595, 32728], [69, -579, -3227, 32603], [0, 0, -5746, 32259], [0, 0, -2682, 32657], [47, 183, -3905, 32533], [0, 0, -6136, 32187], [0, 0, -2793, 32648], [18, 338, -2789, 32646], [0, 0, -5677, 32271], [0, 0, -2740, 32652], [-82, 786, -2605, 32654], [0, 0, -5648, 32277], [0, 0, -2788, 32648]] },
    // 089 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0068500], offset: [0.0318003, 0.0301350, -0.0007933], axes: [2, -3, 1], mirror: 0,
        joints: [[955, 1138, 5931, 32191], [0, 0, -3495, 32580], [0, 0, -1595, 32728], [69, -579, -3242, 32601], [0, 0, -5740, 32260], [0, 0, -2678, 32657], [46, 183, -3924, 32531], [0, 0, -6132, 32188], [0, 0, -2791, 32648], [17, 338, -2808, 32645], [0, 0, -5676, 32272], [0, 0, -2739, 32652], [-82, 786, -2617, 32653], [0, 0, -5646, 32277], [0, 0, -2787, 32648]] },
    // 090 palm
    HandFit { centre: [0.0000000, 0.0002500, 0.0189300], offset: [0.0398424, 0.0276585, -0.0047531], axes: [2, -3, 1], mirror: 1,
        joints: [[3948, -3729, -1383, 32284], [0, 0, -5874, 32236], [0, 0, -1826, 32716], [226, -145, -2617, 32661], [0, 0, -5322, 32332], [0, 0, -2550, 32668], [31, 44, -2529, 32669], [0, 0, -5268, 32341], [0, 0, -2517, 32670], [-30, 216, -2231, 32690], [0, 0, -5112, 32366], [0, 0, -2462, 32674], [-91, 722, -2134, 32689], [0, 0, -5087, 32370], [0, 0, -2483, 32673]] },
    // 091 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0066700], offset: [0.0307186, 0.0267303, -0.0003807], axes: [2, -3, 1], mirror: 0,
        joints: [[832, 1846, 6413, 32069], [0, 0, -3122, 32618], [0, 0, -1735, 32721], [39, -605, -2529, 32664], [0, 0, -5167, 32357], [0, 0, -2445, 32676], [21, 137, -3285, 32602], [0, 0, -5620, 32281], [0, 0, -2603, 32663], [-6, 323, -2307, 32684], [0, 0, -5296, 32336], [0, 0, -2589, 32665], [-95, 786, -2103, 32690], [0, 0, -5301, 32335], [0, 0, -2652, 32659]] },
    // 092 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.0223512, 0.0380353, -0.0114237], axes: [2, -3, 1], mirror: 0,
        joints: [[2500, -5790, 4010, 31903], [0, 0, -2351, 32683], [0, 0, -1450, 32735], [167, -447, -5502, 32298], [0, 0, -7334, 31936], [0, 0, -3430, 32587], [35, 155, -5111, 32366], [0, 0, -7032, 32003], [0, 0, -3237, 32607], [-20, 270, -3608, 32567], [0, 0, -6257, 32164], [0, 0, -2974, 32632], [-50, 887, -2872, 32629], [0, 0, -5905, 32231], [0, 0, -2884, 32640]] },
    // 093 bar
    HandFit { centre: [-0.0154800, 0.0000200, 0.0225300], offset: [0.0428414, 0.0463065, 0.0169903], axes: [3, 2, 1], mirror: 1,
        joints: [[-268, -7521, -1811, 31840], [0, 0, -13587, 29817], [0, 0, -9391, 31393], [178, 119, -6142, 32186], [0, 0, -13097, 30036], [0, 0, -6987, 32013], [-3, -3, -7344, 31933], [0, 0, -13662, 29783], [0, 0, -7268, 31951], [-270, -121, -5056, 32373], [0, 0, -12372, 30342], [0, 0, -6832, 32047], [84, 243, -4248, 32489], [0, 0, -11778, 30577], [0, 0, -6400, 32136]] },
    // 094 bar
    HandFit { centre: [-0.0154800, 0.0000200, 0.0225300], offset: [0.0428414, 0.0463065, 0.0169903], axes: [3, 2, 1], mirror: 1,
        joints: [[-268, -7521, -1811, 31840], [0, 0, -13587, 29817], [0, 0, -9391, 31393], [178, 119, -6142, 32186], [0, 0, -13097, 30036], [0, 0, -6987, 32013], [-3, -3, -7344, 31933], [0, 0, -13662, 29783], [0, 0, -7268, 31951], [-270, -121, -5056, 32373], [0, 0, -12372, 30342], [0, 0, -6832, 32047], [84, 243, -4248, 32489], [0, 0, -11778, 30577], [0, 0, -6400, 32136]] },
    // 095 bar
    HandFit { centre: [-0.0154800, 0.0000200, 0.0215300], offset: [0.0413493, 0.0467403, 0.0209758], axes: [3, 2, 1], mirror: 1,
        joints: [[212, -7620, -1961, 31808], [0, 0, -13588, 29817], [0, 0, -8714, 31587], [183, 129, -5798, 32249], [0, 0, -13312, 29941], [0, 0, -7141, 31979], [-13, -12, -6962, 32019], [0, 0, -13992, 29629], [0, 0, -7488, 31900], [-278, -110, -4929, 32393], [0, 0, -12541, 30272], [0, 0, -6966, 32018], [383, 427, -4733, 32418], [0, 0, -12358, 30347], [0, 0, -6724, 32070]] },
    // 096 bar
    HandFit { centre: [-0.0154800, 0.0000200, 0.0215400], offset: [0.0412968, 0.0468136, 0.0210111], axes: [3, 2, 1], mirror: 1,
        joints: [[91, -7532, -1993, 31827], [0, 0, -13588, 29817], [0, 0, -8792, 31566], [173, 122, -5885, 32233], [0, 0, -13193, 29994], [0, 0, -7055, 31998], [14, 10, -7057, 31998], [0, 0, -13857, 29693], [0, 0, -7391, 31923], [-279, -113, -4973, 32386], [0, 0, -12458, 30307], [0, 0, -6919, 32028], [380, 426, -4767, 32413], [0, 0, -12305, 30369], [0, 0, -6697, 32075]] },
    // 097 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0214600], offset: [0.0609264, 0.0375051, -0.0083393], axes: [1, -2, 3], mirror: 1,
        joints: [[-3840, -12942, -2891, 29716], [0, 0, -11006, 30863], [0, 0, -5618, 32282], [43, 52, -7381, 31925], [0, 0, -12732, 30192], [0, 0, -6335, 32149], [-21, -8, -8175, 31731], [0, 0, -13120, 30026], [0, 0, -6561, 32104], [-134, -94, -7149, 31977], [0, 0, -12452, 30309], [0, 0, -6289, 32158], [-68, -65, -7835, 31816], [0, 0, -12787, 30169], [0, 0, -6463, 32123]] },
    // 098 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0055200], offset: [0.0305364, 0.0299744, -0.0009031], axes: [2, -3, 1], mirror: 0,
        joints: [[888, 1051, 5968, 32190], [0, 0, -3508, 32579], [0, 0, -1600, 32728], [68, -580, -3272, 32598], [0, 0, -5757, 32257], [0, 0, -2686, 32657], [45, 182, -3990, 32523], [0, 0, -6149, 32185], [0, 0, -2793, 32648], [11, 327, -2804, 32645], [0, 0, -5664, 32274], [0, 0, -2733, 32653], [-88, 776, -2595, 32655], [0, 0, -5633, 32279], [0, 0, -2784, 32648]] },
    // 099 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.0319491, 0.0301953, -0.0007891], axes: [2, -3, 1], mirror: 0,
        joints: [[965, 1146, 5918, 32193], [0, 0, -3491, 32581], [0, 0, -1595, 32728], [70, -577, -3228, 32602], [0, 0, -5743, 32260], [0, 0, -2680, 32657], [47, 184, -3908, 32533], [0, 0, -6135, 32188], [0, 0, -2793, 32648], [18, 338, -2791, 32646], [0, 0, -5677, 32272], [0, 0, -2740, 32652], [-82, 786, -2607, 32654], [0, 0, -5648, 32277], [0, 0, -2788, 32648]] },
    // 100 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0964100], offset: [0.0628827, 0.0382032, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3515, -13340, -3363, 29530], [0, 0, -9871, 31245], [0, 0, -5517, 32299], [31, 24, -7165, 31974], [0, 0, -12266, 30385], [0, 0, -6052, 32203], [89, 69, -7899, 31800], [0, 0, -12595, 30250], [0, 0, -6225, 32170], [-70, -57, -6435, 32129], [0, 0, -11744, 30590], [0, 0, -5899, 32232], [-351, -289, -5429, 32311], [0, 0, -11182, 30800], [0, 0, -5673, 32272]] },
    // 101 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0042400], offset: [0.0296282, 0.0376486, -0.0220855], axes: [3, 2, 1], mirror: 0,
        joints: [[581, 189, 7776, 31825], [0, 0, -2096, 32700], [0, 0, -1656, 32725], [61, -615, -4128, 32500], [0, 0, -6271, 32161], [0, 0, -2910, 32638], [-232, -523, -6136, 32182], [0, 0, -7248, 31955], [0, 0, -3153, 32615], [-58, 186, -5336, 32329], [0, 0, -6917, 32029], [0, 0, -3108, 32619], [-55, 947, -4192, 32484], [0, 0, -6407, 32134], [0, 0, -3024, 32627]] },
    // 102 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1180700], offset: [0.0633129, 0.0470746, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-2391, -13083, -2743, 29821], [0, 0, -10415, 31068], [0, 0, -6238, 32168], [81, 70, -4855, 32405], [0, 0, -11144, 30814], [0, 0, -5687, 32270], [72, 61, -5889, 32233], [0, 0, -11736, 30593], [0, 0, -5938, 32225], [-227, -229, -3974, 32524], [0, 0, -10689, 30974], [0, 0, -5557, 32292], [-566, -499, -2980, 32623], [0, 0, -10262, 31119], [0, 0, -5379, 32322]] },
    // 103 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1047600], offset: [0.0573589, 0.0355722, -0.0062144], axes: [1, -2, 3], mirror: 1,
        joints: [[-3408, -12406, -2952, 29990], [0, 0, -10923, 30893], [0, 0, -5665, 32274], [55, 40, -7835, 31816], [0, 0, -13509, 29853], [0, 0, -6785, 32057], [85, 60, -8528, 31638], [0, 0, -13821, 29710], [0, 0, -6948, 32022], [-122, -90, -7053, 31999], [0, 0, -12908, 30118], [0, 0, -6594, 32097], [-503, -370, -5987, 32209], [0, 0, -12296, 30372], [0, 0, -6335, 32149]] },
    // 104 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1301200], offset: [0.0654491, 0.0392526, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3655, -13811, -3226, 29311], [0, 0, -9848, 31252], [0, 0, -5319, 32332], [17, 15, -6744, 32066], [0, 0, -11844, 30552], [0, 0, -5813, 32247], [105, 84, -7497, 31898], [0, 0, -12221, 30403], [0, 0, -6007, 32212], [-46, -40, -6050, 32204], [0, 0, -11375, 30729], [0, 0, -5683, 32270], [-293, -258, -5061, 32371], [0, 0, -10794, 30938], [0, 0, -5449, 32311]] },
    // 105 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1307500], offset: [0.0693885, 0.0405110, -0.0030388], axes: [1, -2, 3], mirror: 1,
        joints: [[-3475, -14483, -3666, 28955], [0, 0, -8371, 31680], [0, 0, -5403, 32319], [4, -4, -6348, 32146], [0, 0, -11272, 30767], [0, 0, -5546, 32294], [87, 74, -7063, 31997], [0, 0, -11700, 30607], [0, 0, -5765, 32256], [-65, -58, -5681, 32271], [0, 0, -10932, 30890], [0, 0, -5474, 32307], [-300, -259, -4795, 32412], [0, 0, -10452, 31055], [0, 0, -5287, 32338]] },
    // 106 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1307500], offset: [0.0693885, 0.0405110, -0.0030388], axes: [1, -2, 3], mirror: 1,
        joints: [[-3475, -14483, -3666, 28955], [0, 0, -8371, 31680], [0, 0, -5403, 32319], [4, -4, -6348, 32146], [0, 0, -11272, 30767], [0, 0, -5546, 32294], [87, 74, -7063, 31997], [0, 0, -11700, 30607], [0, 0, -5765, 32256], [-65, -58, -5681, 32271], [0, 0, -10932, 30890], [0, 0, -5474, 32307], [-300, -259, -4795, 32412], [0, 0, -10452, 31055], [0, 0, -5287, 32338]] },
    // 107 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1046800], offset: [0.0590224, 0.0361447, 0.0011317], axes: [1, -2, 3], mirror: 1,
        joints: [[-3692, -12296, -3252, 29971], [0, 0, -11128, 30819], [0, 0, -4884, 32401], [41, 17, -7883, 31805], [0, 0, -13352, 29923], [0, 0, -6656, 32084], [74, 94, -8524, 31639], [0, 0, -13732, 29751], [0, 0, -6872, 32038], [-86, -64, -7019, 32006], [0, 0, -12817, 30156], [0, 0, -6515, 32113], [-470, -353, -5881, 32230], [0, 0, -12174, 30422], [0, 0, -6256, 32164]] },
    // 108 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1229100], offset: [0.0680578, 0.0378287, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3922, -14257, -3614, 29017], [0, 0, -8898, 31536], [0, 0, -5582, 32288], [23, -2, -7089, 31991], [0, 0, -11829, 30557], [0, 0, -5774, 32254], [73, 114, -7729, 31842], [0, 0, -12196, 30413], [0, 0, -5985, 32216], [-13, -12, -6338, 32148], [0, 0, -11435, 30707], [0, 0, -5731, 32262], [-229, -198, -5528, 32296], [0, 0, -11016, 30860], [0, 0, -5565, 32291]] },
    // 109 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0929700], offset: [0.0693034, 0.0381611, -0.0145629], axes: [1, -2, 3], mirror: 1,
        joints: [[-4263, -14961, -2964, 28686], [0, 0, -9125, 31471], [0, 0, -6335, 32149], [-10, -9, -6399, 32136], [0, 0, -11296, 30758], [0, 0, -5560, 32292], [88, 77, -7021, 32006], [0, 0, -11660, 30622], [0, 0, -5749, 32259], [-59, -55, -5564, 32291], [0, 0, -10824, 30927], [0, 0, -5424, 32315], [-328, -312, -4511, 32452], [0, 0, -10228, 31130], [0, 0, -5178, 32355]] },
    // 110 handle
    HandFit { centre: [0.0000000, 0.0000000, 0.1940000], offset: [0.0316056, 0.0282624, 0.0010000], axes: [3, -2, -1], mirror: 1,
        joints: [[1958, -6008, -3825, 31924], [0, 0, -13553, 29833], [0, 0, -8285, 31702], [-368, -133, -12038, 30473], [0, 0, -20098, 25880], [0, 0, -10751, 30953], [193, 79, -12596, 30248], [0, 0, -20258, 25755], [0, 0, -10808, 30933], [-314, -60, -11183, 30798], [0, 0, -19338, 26452], [0, 0, -10382, 31079], [-939, -280, -13261, 29948], [0, 0, 23311, -23027], [0, 0, -12570, 30260]] },
    // 111 handle
    HandFit { centre: [0.0000000, -0.0190000, 0.2630000], offset: [0.0323833, 0.0179259, -0.0122547], axes: [2, 3, -1], mirror: 0,
        joints: [[-276, -2825, -3662, 32438], [0, 0, -13555, 29832], [0, 0, -9854, 31250], [-1320, -477, -14994, 29101], [0, 0, -18677, 26923], [0, 0, -9841, 31254], [65, -45, -15136, 29061], [0, 0, -19050, 26661], [0, 0, -10036, 31192], [-24, 131, -12906, 30118], [0, 0, -18553, 27009], [0, 0, -10044, 31190], [-285, -44, -14349, 29457], [0, 0, -21691, 24559], [0, 0, -11801, 30568]] },
    // 112 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0536900], offset: [0.0641855, 0.0372854, 0.0005895], axes: [1, -2, 3], mirror: 1,
        joints: [[-2852, -13461, -4676, 29368], [0, 0, -7049, 32000], [0, 0, -5497, 32303], [1, -8, -7545, 31886], [0, 0, -12388, 30335], [0, 0, -6074, 32199], [-29, -21, -8613, 31615], [0, 0, -13076, 30045], [0, 0, -6401, 32136], [-29, -19, -7602, 31873], [0, 0, -12476, 30299], [0, 0, -6201, 32175], [92, 57, -7920, 31795], [0, 0, -12613, 30242], [0, 0, -6298, 32156]] },
    // 113 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.0617498, 0.0363208, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3991, -13041, -3584, 29578], [0, 0, -10382, 31079], [0, 0, -4212, 32495], [27, 12, -7584, 31877], [0, 0, -12835, 30149], [0, 0, -6358, 32144], [73, 98, -8191, 31726], [0, 0, -13247, 29970], [0, 0, -6601, 32095], [-79, -62, -6758, 32062], [0, 0, -12388, 30335], [0, 0, -6265, 32163], [-370, -288, -5824, 32242], [0, 0, -11858, 30546], [0, 0, -6057, 32202]] },
    // 114 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0536900], offset: [0.0641855, 0.0372854, 0.0005895], axes: [1, -2, 3], mirror: 1,
        joints: [[-2852, -13461, -4676, 29368], [0, 0, -7049, 32000], [0, 0, -5497, 32303], [1, -8, -7545, 31886], [0, 0, -12388, 30335], [0, 0, -6074, 32199], [-29, -21, -8613, 31615], [0, 0, -13076, 30045], [0, 0, -6401, 32136], [-29, -19, -7602, 31873], [0, 0, -12476, 30299], [0, 0, -6201, 32175], [92, 57, -7920, 31795], [0, 0, -12613, 30242], [0, 0, -6298, 32156]] },
    // 115 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0674400], offset: [0.0477042, 0.0383307, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-1735, -10235, -2780, 30954], [0, 0, -11775, 30578], [0, 0, -6212, 32173], [61, -2, -8544, 31633], [0, 0, -14763, 29253], [0, 0, -7651, 31861], [32, 21, -9182, 31454], [0, 0, -15037, 29113], [0, 0, -7790, 31827], [-138, -91, -7743, 31839], [0, 0, -13967, 29641], [0, 0, -7343, 31934], [-1047, -835, -5680, 32243], [0, 0, -12453, 30308], [0, 0, -6628, 32090]] },
    // 116 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0674400], offset: [0.0477042, 0.0383307, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-1735, -10235, -2780, 30954], [0, 0, -11775, 30578], [0, 0, -6212, 32173], [61, -2, -8544, 31633], [0, 0, -14763, 29253], [0, 0, -7651, 31861], [32, 21, -9182, 31454], [0, 0, -15037, 29113], [0, 0, -7790, 31827], [-138, -91, -7743, 31839], [0, 0, -13967, 29641], [0, 0, -7343, 31934], [-1047, -835, -5680, 32243], [0, 0, -12453, 30308], [0, 0, -6628, 32090]] },
    // 117 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0604200], offset: [0.0650065, 0.0375386, 0.0011217], axes: [1, -2, 3], mirror: 1,
        joints: [[-2842, -13577, -4639, 29321], [0, 0, -7027, 32005], [0, 0, -5482, 32305], [-7, -16, -7446, 31910], [0, 0, -12301, 30370], [0, 0, -6026, 32208], [-28, -21, -8465, 31655], [0, 0, -12944, 30102], [0, 0, -6337, 32148], [-13, -3, -7488, 31900], [0, 0, -12335, 30356], [0, 0, -6135, 32188], [88, 59, -7701, 31849], [0, 0, -12402, 30329], [0, 0, -6190, 32177]] },
    // 118 pack
    HandFit { centre: [-0.0558453, -0.0000000, -0.0764000], offset: [0.0311404, 0.0344845, 0.0061370], axes: [2, 1, 3], mirror: 1,
        joints: [[776, -4806, -6686, 31706], [0, 0, -6660, 32083], [0, 0, -6668, 32081], [223, 189, 1533, 32730], [0, 0, -5682, 32271], [0, 0, -3209, 32610], [-6, -23, 767, 32758], [0, 0, -5891, 32233], [0, 0, -3333, 32597], [-43, -145, 749, 32758], [0, 0, -5881, 32235], [0, 0, -3381, 32592], [29, 58, -764, 32758], [0, 0, -6666, 32082], [0, 0, -3742, 32553]] },
    // 119 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0915800], offset: [0.0604335, 0.0356624, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3926, -12825, -3536, 29686], [0, 0, -10665, 30983], [0, 0, -3866, 32538], [99, -76, -7787, 31828], [0, 0, -13124, 30024], [0, 0, -6503, 32115], [70, 100, -8410, 31669], [0, 0, -13504, 29855], [0, 0, -6738, 32067], [-95, -72, -6956, 32020], [0, 0, -12637, 30232], [0, 0, -6410, 32134], [-398, -304, -6025, 32204], [0, 0, -12104, 30449], [0, 0, -6199, 32175]] },
    // 120 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0915800], offset: [0.0604335, 0.0356624, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3926, -12825, -3536, 29686], [0, 0, -10665, 30983], [0, 0, -3866, 32538], [99, -76, -7787, 31828], [0, 0, -13124, 30024], [0, 0, -6503, 32115], [70, 100, -8410, 31669], [0, 0, -13504, 29855], [0, 0, -6738, 32067], [-95, -72, -6956, 32020], [0, 0, -12637, 30232], [0, 0, -6410, 32134], [-398, -304, -6025, 32204], [0, 0, -12104, 30449], [0, 0, -6199, 32175]] },
    // 121 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0684500], offset: [0.0594469, 0.0370734, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3389, -12806, -2951, 29824], [0, 0, -10928, 30891], [0, 0, -5612, 32283], [52, 39, -7368, 31928], [0, 0, -13041, 30060], [0, 0, -6507, 32114], [96, 67, -8093, 31752], [0, 0, -13378, 29912], [0, 0, -6683, 32078], [-105, -78, -6588, 32098], [0, 0, -12470, 30301], [0, 0, -6336, 32149], [-507, -369, -5537, 32290], [0, 0, -11877, 30539], [0, 0, -6102, 32194]] },
    // 122 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0684500], offset: [0.0594469, 0.0370734, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3389, -12806, -2951, 29824], [0, 0, -10928, 30891], [0, 0, -5612, 32283], [52, 39, -7368, 31928], [0, 0, -13041, 30060], [0, 0, -6507, 32114], [96, 67, -8093, 31752], [0, 0, -13378, 29912], [0, 0, -6683, 32078], [-105, -78, -6588, 32098], [0, 0, -12470, 30301], [0, 0, -6336, 32149], [-507, -369, -5537, 32290], [0, 0, -11877, 30539], [0, 0, -6102, 32194]] },
    // 123 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0684500], offset: [0.0594469, 0.0370734, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3389, -12806, -2951, 29824], [0, 0, -10928, 30891], [0, 0, -5612, 32283], [52, 39, -7368, 31928], [0, 0, -13041, 30060], [0, 0, -6507, 32114], [96, 67, -8093, 31752], [0, 0, -13378, 29912], [0, 0, -6683, 32078], [-105, -78, -6588, 32098], [0, 0, -12470, 30301], [0, 0, -6336, 32149], [-507, -369, -5537, 32290], [0, 0, -11877, 30539], [0, 0, -6102, 32194]] },
    // 124 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.0617498, 0.0363208, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3991, -13041, -3584, 29578], [0, 0, -10382, 31079], [0, 0, -4212, 32495], [27, 12, -7584, 31877], [0, 0, -12835, 30149], [0, 0, -6358, 32144], [73, 98, -8191, 31726], [0, 0, -13247, 29970], [0, 0, -6601, 32095], [-79, -62, -6758, 32062], [0, 0, -12388, 30335], [0, 0, -6265, 32163], [-370, -288, -5824, 32242], [0, 0, -11858, 30546], [0, 0, -6057, 32202]] },
    // 125 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0047900], offset: [0.0297534, 0.0301016, -0.0007610], axes: [2, -3, 1], mirror: 0,
        joints: [[970, 1131, 5919, 32194], [0, 0, -3487, 32581], [0, 0, -1597, 32728], [67, -580, -3249, 32600], [0, 0, -5737, 32261], [0, 0, -2676, 32658], [45, 182, -3933, 32530], [0, 0, -6130, 32188], [0, 0, -2789, 32648], [17, 338, -2813, 32644], [0, 0, -5673, 32272], [0, 0, -2737, 32653], [-78, 791, -2618, 32653], [0, 0, -5642, 32278], [0, 0, -2785, 32648]] },
    // 126 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.0221062, 0.0374167, -0.0096967], axes: [2, -3, 1], mirror: 0,
        joints: [[2394, -5528, 4337, 31915], [0, 0, -2421, 32677], [0, 0, -1482, 32733], [300, -304, -5624, 32278], [0, 0, -7602, 31873], [0, 0, -3591, 32570], [99, 124, -5350, 32327], [0, 0, -7430, 31914], [0, 0, -3493, 32580], [25, 341, -3841, 32539], [0, 0, -6568, 32102], [0, 0, -3134, 32617], [-81, 840, -3087, 32610], [0, 0, -6144, 32186], [0, 0, -2977, 32632]] },
    // 127 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0045800], offset: [0.0295508, 0.0300601, -0.0008280], axes: [2, -3, 1], mirror: 0,
        joints: [[892, 1090, 5984, 32185], [0, 0, -3508, 32579], [0, 0, -1597, 32728], [68, -581, -3264, 32599], [0, 0, -5736, 32261], [0, 0, -2675, 32658], [45, 182, -3950, 32528], [0, 0, -6130, 32188], [0, 0, -2788, 32648], [17, 338, -2831, 32643], [0, 0, -5678, 32271], [0, 0, -2738, 32652], [-85, 783, -2634, 32651], [0, 0, -5649, 32276], [0, 0, -2788, 32648]] },
    // 128 pack
    HandFit { centre: [0.0515167, 0.0000000, -0.0619400], offset: [0.0259562, 0.0380843, 0.0086403], axes: [-2, 1, -3], mirror: 1,
        joints: [[6090, -6057, -5857, 31074], [0, 0, -11140, 30815], [0, 0, -3502, 32579], [261, 264, 1517, 32730], [0, 0, -5842, 32242], [0, 0, -3266, 32604], [-3, -7, 285, 32766], [0, 0, -6312, 32153], [0, 0, -3519, 32577], [-60, 15, -99, 32767], [0, 0, -6508, 32114], [0, 0, -3664, 32561], [-2, -25, -2102, 32700], [0, 0, -7571, 31880], [0, 0, -4156, 32502]] },
    // 129 pack
    HandFit { centre: [0.0515167, 0.0000000, -0.0619400], offset: [0.0259562, 0.0380843, 0.0086403], axes: [-2, 1, -3], mirror: 1,
        joints: [[6090, -6057, -5857, 31074], [0, 0, -11140, 30815], [0, 0, -3502, 32579], [261, 264, 1517, 32730], [0, 0, -5842, 32242], [0, 0, -3266, 32604], [-3, -7, 285, 32766], [0, 0, -6312, 32153], [0, 0, -3519, 32577], [-60, 15, -99, 32767], [0, 0, -6508, 32114], [0, 0, -3664, 32561], [-2, -25, -2102, 32700], [0, 0, -7571, 31880], [0, 0, -4156, 32502]] },
    // 130 pack
    HandFit { centre: [0.0515167, 0.0000000, -0.0619400], offset: [0.0259562, 0.0380843, 0.0086403], axes: [-2, 1, -3], mirror: 1,
        joints: [[6090, -6057, -5857, 31074], [0, 0, -11140, 30815], [0, 0, -3502, 32579], [261, 264, 1517, 32730], [0, 0, -5842, 32242], [0, 0, -3266, 32604], [-3, -7, 285, 32766], [0, 0, -6312, 32153], [0, 0, -3519, 32577], [-60, 15, -99, 32767], [0, 0, -6508, 32114], [0, 0, -3664, 32561], [-2, -25, -2102, 32700], [0, 0, -7571, 31880], [0, 0, -4156, 32502]] },
    // 131 bar
    HandFit { centre: [-0.0200000, -0.0160000, 0.0124200], offset: [0.0356533, 0.0299965, 0.0219863], axes: [3, 2, 1], mirror: 2,
        joints: [[-4241, -6186, 1362, 31868], [0, 0, -13588, 29817], [0, 0, -15130, 29065], [687, 568, -7525, 31879], [0, 0, -15245, 29004], [0, 0, -8321, 31693], [-14, -7, -9250, 31434], [0, 0, -16826, 28117], [0, 0, -8983, 31512], [-694, -346, -7255, 31944], [0, 0, -16768, 28152], [0, 0, -9222, 31443], [-521, 47, -10573, 31010], [0, 0, -22675, 23654], [0, 0, -12777, 30173]] },
    // 132 bar
    HandFit { centre: [-0.0200000, -0.0160000, 0.0124200], offset: [0.0356533, 0.0299965, 0.0219863], axes: [3, 2, 1], mirror: 2,
        joints: [[-4241, -6186, 1362, 31868], [0, 0, -13588, 29817], [0, 0, -15130, 29065], [687, 568, -7525, 31879], [0, 0, -15245, 29004], [0, 0, -8321, 31693], [-14, -7, -9250, 31434], [0, 0, -16826, 28117], [0, 0, -8983, 31512], [-694, -346, -7255, 31944], [0, 0, -16768, 28152], [0, 0, -9222, 31443], [-521, 47, -10573, 31010], [0, 0, -22675, 23654], [0, 0, -12777, 30173]] },
    // 133 pack
    HandFit { centre: [-0.0667878, -0.0003700, -0.0556500], offset: [0.0293640, 0.0332735, -0.0094208], axes: [2, 1, 3], mirror: 1,
        joints: [[6607, -7873, -4723, 30753], [0, 0, -11746, 30589], [0, 0, -3441, 32586], [177, 190, 1652, 32724], [0, 0, -5870, 32237], [0, 0, -3290, 32601], [-4, -18, 885, 32755], [0, 0, -6081, 32198], [0, 0, -3423, 32588], [-119, -200, 865, 32755], [0, 0, -6089, 32196], [0, 0, -3492, 32580], [-168, -445, -2352, 32679], [0, 0, -7771, 31832], [0, 0, -4239, 32492]] },
    // 134 pack
    HandFit { centre: [-0.0667878, -0.0003700, -0.0561900], offset: [0.0293638, 0.0333121, -0.0080479], axes: [2, 1, 3], mirror: 1,
        joints: [[6568, -7842, -4774, 30761], [0, 0, -11728, 30596], [0, 0, -3338, 32596], [176, 191, 1639, 32725], [0, 0, -5847, 32241], [0, 0, -3279, 32603], [-4, -18, 874, 32755], [0, 0, -6062, 32201], [0, 0, -3414, 32589], [-106, -187, 859, 32755], [0, 0, -6075, 32199], [0, 0, -3486, 32581], [-138, -378, -2146, 32694], [0, 0, -7675, 31855], [0, 0, -4203, 32496]] },
    // 135 bar
    HandFit { centre: [-0.0425000, 0.0000000, 0.0210000], offset: [0.0189510, 0.0187499, 0.0219992], axes: [3, 1, -2], mirror: 2,
        joints: [[8642, -7881, -13427, 27506], [0, 0, -13549, 29834], [0, 0, -15128, 29066], [6434, 930, -22135, 23270], [0, 0, -17073, 27968], [0, 0, -7104, 31988], [6498, 105, -18985, 25904], [0, 0, -22759, 23574], [0, 0, -11209, 30790], [4445, 1170, -11150, 30467], [0, 0, 25211, -20930], [0, 0, -13621, 29802], [513, 562, -6227, 32161], [0, 0, 25792, -20211], [0, 0, -12404, 30328]] },
    // 136 pack
    HandFit { centre: [-0.0268796, -0.0013600, -0.0729200], offset: [0.0300699, 0.0330060, 0.0032843], axes: [2, 1, 3], mirror: 1,
        joints: [[7966, -8897, -4855, 30124], [0, 0, -10886, 30906], [0, 0, -5929, 32226], [184, 168, -1868, 32713], [0, 0, -8309, 31696], [0, 0, -4386, 32472], [48, 141, -3397, 32590], [0, 0, -8795, 31565], [0, 0, -4549, 32450], [-160, -249, -1687, 32722], [0, 0, -7714, 31846], [0, 0, -4202, 32497], [110, 172, -2112, 32698], [0, 0, -7875, 31807], [0, 0, -4281, 32486]] },
    // 137 pack
    HandFit { centre: [-0.0268796, -0.0013600, -0.0729200], offset: [0.0300692, 0.0330063, 0.0032834], axes: [2, 1, 3], mirror: 1,
        joints: [[7976, -8903, -4855, 30120], [0, 0, -10884, 30906], [0, 0, -5928, 32226], [183, 168, -1868, 32713], [0, 0, -8308, 31696], [0, 0, -4385, 32472], [48, 142, -3396, 32590], [0, 0, -8796, 31564], [0, 0, -4549, 32450], [-161, -249, -1685, 32722], [0, 0, -7717, 31845], [0, 0, -4204, 32496], [111, 173, -2109, 32698], [0, 0, -7881, 31805], [0, 0, -4284, 32486]] },
    // 138 pack
    HandFit { centre: [-0.0268796, -0.0013800, -0.0729200], offset: [0.0300445, 0.0330133, 0.0032287], axes: [2, 1, 3], mirror: 1,
        joints: [[8619, -9202, -4882, 29848], [0, 0, -10672, 30980], [0, 0, -5842, 32242], [188, 172, -1839, 32714], [0, 0, -8368, 31680], [0, 0, -4414, 32468], [45, 137, -3347, 32595], [0, 0, -8871, 31543], [0, 0, -4586, 32445], [-173, -245, -1599, 32727], [0, 0, -7842, 31815], [0, 0, -4278, 32487], [96, 157, -2024, 32704], [0, 0, -7963, 31785], [0, 0, -4335, 32479]] },
    // 139 pack
    HandFit { centre: [-0.0268796, -0.0013800, -0.0729200], offset: [0.0300471, 0.0330047, 0.0032765], axes: [2, 1, 3], mirror: 1,
        joints: [[8079, -8950, -4848, 30080], [0, 0, -10860, 30915], [0, 0, -5918, 32228], [183, 168, -1864, 32713], [0, 0, -8316, 31694], [0, 0, -4389, 32472], [48, 141, -3380, 32592], [0, 0, -8822, 31557], [0, 0, -4561, 32448], [-172, -246, -1660, 32724], [0, 0, -7755, 31836], [0, 0, -4227, 32493], [120, 179, -2078, 32700], [0, 0, -7930, 31793], [0, 0, -4308, 32483]] },
    // 140 bar
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.0424564, 0.0285724, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-3974, -8152, -182, 31487], [0, 0, -13588, 29817], [0, 0, -12106, 30449], [-114, -51, -9848, 31252], [0, 0, -17810, 27504], [0, 0, -9398, 31390], [98, 58, -9993, 31206], [0, 0, -18294, 27185], [0, 0, -9705, 31297], [-895, -318, -8082, 31740], [0, 0, -18164, 27272], [0, 0, -9836, 31256], [-1010, -239, -11067, 30824], [0, 0, -21672, 24576], [0, 0, -11884, 30536]] },
    // 141 bar
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.0423956, 0.0286426, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-3587, -8282, -200, 31499], [0, 0, -13588, 29817], [0, 0, -11989, 30495], [79, -162, -10260, 31119], [0, 0, -17350, 27797], [0, 0, -9102, 31477], [-200, -399, -10772, 30942], [0, 0, -17727, 27557], [0, 0, -9122, 31472], [-919, -418, -8506, 31628], [0, 0, -17736, 27552], [0, 0, -9425, 31382], [-1005, -220, -11444, 30686], [0, 0, -21638, 24607], [0, 0, -11824, 30559]] },
    // 142 bar
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.0425238, 0.0281762, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-3535, -8429, -18, 31466], [0, 0, -13588, 29817], [0, 0, -12047, 30472], [254, 0, -10572, 31014], [0, 0, -17113, 27943], [0, 0, -9155, 31462], [-350, -163, -10357, 31085], [0, 0, -18096, 27317], [0, 0, -9568, 31339], [-870, -379, -8253, 31696], [0, 0, -18083, 27326], [0, 0, -9781, 31273], [-981, -227, -11167, 30789], [0, 0, -21641, 24604], [0, 0, -11865, 30543]] },
    // 143 bar
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.0424480, 0.0285822, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-3534, -8328, -201, 31493], [0, 0, -13588, 29817], [0, 0, -11943, 30513], [-170, -69, -10014, 31199], [0, 0, -17588, 27647], [0, 0, -9204, 31448], [54, 23, -10003, 31203], [0, 0, -18309, 27174], [0, 0, -9639, 31317], [-836, -344, -8033, 31754], [0, 0, -18195, 27251], [0, 0, -9831, 31257], [-978, -229, -11019, 30842], [0, 0, -21700, 24552], [0, 0, -11890, 30534]] },
    // 144 bar
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.0425636, 0.0285193, 0.0021090], axes: [3, 2, 1], mirror: 1,
        joints: [[-4274, -8132, -225, 31452], [0, 0, -13588, 29817], [0, 0, -11970, 30502], [-136, -61, -10032, 31193], [0, 0, -17614, 27630], [0, 0, -9286, 31424], [122, 62, -10202, 31138], [0, 0, -18107, 27309], [0, 0, -9589, 31333], [-905, -381, -8186, 31713], [0, 0, -18063, 27339], [0, 0, -9777, 31274], [-994, -229, -11149, 30795], [0, 0, -21623, 24619], [0, 0, -11863, 30544]] },
    // 145 bar
    HandFit { centre: [-0.0154800, 0.0000200, 0.0215300], offset: [0.0413493, 0.0467403, 0.0209758], axes: [3, 2, 1], mirror: 1,
        joints: [[212, -7620, -1961, 31808], [0, 0, -13588, 29817], [0, 0, -8714, 31587], [183, 129, -5798, 32249], [0, 0, -13312, 29941], [0, 0, -7141, 31979], [-13, -12, -6962, 32019], [0, 0, -13992, 29629], [0, 0, -7488, 31900], [-278, -110, -4929, 32393], [0, 0, -12541, 30272], [0, 0, -6966, 32018], [383, 427, -4733, 32418], [0, 0, -12358, 30347], [0, 0, -6724, 32070]] },
    // 146 palm
    HandFit { centre: [0.0000000, 0.0000000, 0.0146500], offset: [0.0350423, 0.0384932, -0.0042813], axes: [2, -3, 1], mirror: 1,
        joints: [[3411, -3153, -522, 32432], [0, 0, -5866, 32238], [0, 0, -1708, 32722], [182, -282, -2575, 32664], [0, 0, -5692, 32269], [0, 0, -2653, 32659], [41, 143, -2604, 32663], [0, 0, -5690, 32269], [0, 0, -2661, 32659], [-14, 256, -2108, 32698], [0, 0, -5315, 32333], [0, 0, -2544, 32668], [-52, 825, -1788, 32708], [0, 0, -5083, 32370], [0, 0, -2481, 32673]] },
    // 147 bar
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.0338869, 0.0363188, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-958, -6126, 632, 32169], [0, 0, -13588, 29817], [0, 0, -14433, 29417], [-5, 7, -9040, 31495], [0, 0, -16856, 28099], [0, 0, -8998, 31507], [-96, -50, -9480, 31365], [0, 0, -17678, 27589], [0, 0, -9423, 31383], [-1310, -640, -6899, 31999], [0, 0, -17116, 27942], [0, 0, -9324, 31412], [-1645, -408, -10416, 31021], [0, 0, -23072, 23267], [0, 0, -12808, 30160]] },
    // 148 pack
    HandFit { centre: [-0.0207500, -0.0150000, 0.0120000], offset: [0.0262493, 0.0444438, 0.0069818], axes: [3, 2, 1], mirror: 1,
        joints: [[4993, -5525, -5369, 31455], [0, 0, -11124, 30821], [0, 0, -5530, 32297], [112, 228, -627, 32760], [0, 0, -12191, 30415], [0, 0, -6255, 32165], [93, 531, -1818, 32712], [0, 0, -13401, 29901], [0, 0, -6726, 32069], [-159, -233, -368, 32764], [0, 0, -10431, 31062], [0, 0, -5542, 32295], [35, 188, 190, 32766], [0, 0, -9138, 31467], [0, 0, -4914, 32396]] },
    // 149 pack
    HandFit { centre: [-0.0486733, 0.0000400, -0.0713200], offset: [0.0317687, 0.0330000, -0.0020061], axes: [2, 1, 3], mirror: 1,
        joints: [[6854, -8070, -6305, 30361], [0, 0, -9623, 31322], [0, 0, -2800, 32647], [285, 241, 1193, 32743], [0, 0, -6569, 32102], [0, 0, -3595, 32569], [-1, -3, 128, 32767], [0, 0, -6687, 32077], [0, 0, -3685, 32559], [-96, -166, 409, 32764], [0, 0, -6366, 32143], [0, 0, -3598, 32569], [16, 49, -925, 32754], [0, 0, -6996, 32011], [0, 0, -3897, 32534]] },
    // 150 bar
    HandFit { centre: [-0.0119400, -0.0000100, 0.0157200], offset: [0.0424230, 0.0285314, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-3427, -8373, -174, 31493], [0, 0, -13588, 29817], [0, 0, -11899, 30530], [213, -80, -10373, 31081], [0, 0, -17320, 27816], [0, 0, -8942, 31523], [-419, -460, -10075, 31173], [0, 0, -18313, 27172], [0, 0, -9627, 31321], [-842, -348, -8062, 31747], [0, 0, -18182, 27260], [0, 0, -9820, 31261], [-988, -228, -11062, 30827], [0, 0, -21699, 24553], [0, 0, -11886, 30535]] },
    // 151 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1054200], offset: [0.0613397, 0.0283312, 0.0029156], axes: [1, -2, 3], mirror: 1,
        joints: [[-4565, -13755, -3842, 29136], [0, 0, -9636, 31318], [0, 0, -4855, 32405], [48, 92, -8996, 31508], [0, 0, -14065, 29595], [0, 0, -6930, 32026], [152, 99, -9453, 31373], [0, 0, -14144, 29557], [0, 0, -6985, 32014], [-103, -67, -8209, 31722], [0, 0, -13326, 29935], [0, 0, -6658, 32083], [203, 132, -8543, 31633], [0, 0, -13423, 29891], [0, 0, -6728, 32069]] },
    // 152 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1018000], offset: [0.0722469, 0.0489798, 0.0033469], axes: [1, -2, 3], mirror: 1,
        joints: [[-3567, -15341, 343, 28731], [0, 0, -13588, 29817], [0, 0, -7275, 31949], [135, 96, -3018, 32627], [0, 0, -9272, 31428], [0, 0, -4651, 32435], [24, 28, -3937, 32530], [0, 0, -9706, 31297], [0, 0, -4887, 32401], [-234, -257, -2830, 32643], [0, 0, -9130, 31469], [0, 0, -4686, 32430], [-58, -61, -3742, 32552], [0, 0, -9679, 31305], [0, 0, -4959, 32390]] },
    // 153 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1286500], offset: [0.0700794, 0.0489999, -0.0000001], axes: [1, -2, 3], mirror: 1,
        joints: [[-2382, -12948, -1969, 29941], [0, 0, -11578, 30653], [0, 0, -5657, 32275], [26, 24, -4757, 32420], [0, 0, -9621, 31323], [0, 0, -4728, 32424], [81, 156, -5720, 32263], [0, 0, -10505, 31037], [0, 0, -5168, 32357], [-190, -212, -3686, 32558], [0, 0, -9698, 31299], [0, 0, -4961, 32389], [-244, -254, -3153, 32613], [0, 0, -9619, 31323], [0, 0, -4957, 32390]] },
    // 154 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1138400], offset: [0.0658449, 0.0363366, -0.0045613], axes: [1, -2, 3], mirror: 1,
        joints: [[-3800, -14019, -3848, 29119], [0, 0, -8478, 31651], [0, 0, -5610, 32283], [20, 9, -7387, 31923], [0, 0, -12110, 30447], [0, 0, -5947, 32223], [139, 109, -7870, 31807], [0, 0, -12403, 30329], [0, 0, -6105, 32193], [-29, -24, -6411, 32134], [0, 0, -11520, 30675], [0, 0, -5749, 32259], [-265, -225, -5419, 32314], [0, 0, -10932, 30889], [0, 0, -5504, 32301]] },
    // 155 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1167700], offset: [0.0827527, 0.0456475, -0.0219994], axes: [1, -2, 3], mirror: 1,
        joints: [[5341, 15285, 1160, -28463], [0, 0, -11295, 30759], [0, 0, -7320, 31939], [-204, -93, -4284, 32485], [0, 0, -9200, 31449], [0, 0, -4592, 32444], [103, 151, -3953, 32527], [0, 0, -9196, 31450], [0, 0, -4612, 32441], [-482, -614, -1411, 32727], [0, 0, -7909, 31798], [0, 0, -4118, 32507], [-231, -130, -1548, 32729], [0, 0, -8032, 31767], [0, 0, -4179, 32499]] },
    // 156 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1138500], offset: [0.0617571, 0.0449514, 0.0000001], axes: [1, -2, 3], mirror: 1,
        joints: [[-2059, -12544, -3145, 30037], [0, 0, -9935, 31225], [0, 0, -6374, 32141], [55, 39, -5915, 32229], [0, 0, -11987, 30496], [0, 0, -6087, 32197], [91, 71, -6855, 32042], [0, 0, -12609, 30244], [0, 0, -6372, 32141], [-178, -173, -4832, 32408], [0, 0, -11465, 30696], [0, 0, -5964, 32220], [-649, -607, -3248, 32594], [0, 0, -10620, 30998], [0, 0, -5602, 32285]] },
    // 157 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1180000], offset: [0.0678544, 0.0489853, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-2071, -13194, -1927, 29860], [0, 0, -11340, 30742], [0, 0, -6161, 32183], [31, 33, -4557, 32448], [0, 0, -10042, 31190], [0, 0, -5046, 32376], [63, 137, -5734, 32261], [0, 0, -10721, 30963], [0, 0, -5257, 32342], [-193, -215, -3711, 32555], [0, 0, -9700, 31298], [0, 0, -4938, 32393], [-282, -326, -2873, 32638], [0, 0, -9443, 31377], [0, 0, -4850, 32406]] },
    // 158 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.0617498, 0.0363208, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3991, -13041, -3584, 29578], [0, 0, -10382, 31079], [0, 0, -4212, 32495], [27, 12, -7584, 31877], [0, 0, -12835, 30149], [0, 0, -6358, 32144], [73, 98, -8191, 31726], [0, 0, -13247, 29970], [0, 0, -6601, 32095], [-79, -62, -6758, 32062], [0, 0, -12388, 30335], [0, 0, -6265, 32163], [-370, -288, -5824, 32242], [0, 0, -11858, 30546], [0, 0, -6057, 32202]] },
    // 159 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0963400], offset: [0.0628827, 0.0382032, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3515, -13340, -3363, 29530], [0, 0, -9871, 31245], [0, 0, -5517, 32299], [31, 24, -7165, 31974], [0, 0, -12266, 30385], [0, 0, -6052, 32203], [89, 69, -7899, 31800], [0, 0, -12595, 30250], [0, 0, -6225, 32170], [-70, -57, -6435, 32129], [0, 0, -11744, 30590], [0, 0, -5899, 32232], [-351, -289, -5429, 32311], [0, 0, -11182, 30800], [0, 0, -5673, 32272]] },
    // 160 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0811200], offset: [0.0705537, 0.0379281, 0.0051831], axes: [1, -2, 3], mirror: 1,
        joints: [[-4533, -14816, -3214, 28693], [0, 0, -9954, 31218], [0, 0, -4743, 32422], [92, 79, -6545, 32106], [0, 0, -11743, 30590], [0, 0, -5762, 32256], [93, 77, -7300, 31943], [0, 0, -12024, 30481], [0, 0, -5906, 32230], [-57, -48, -5967, 32219], [0, 0, -11230, 30783], [0, 0, -5606, 32284], [-205, -181, -5163, 32356], [0, 0, -10784, 30942], [0, 0, -5442, 32312]] },
    // 161 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.0603471, 0.0355484, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3911, -12813, -3551, 29692], [0, 0, -10638, 30992], [0, 0, -3769, 32549], [99, -89, -7820, 31820], [0, 0, -13159, 30008], [0, 0, -6515, 32113], [68, 103, -8437, 31662], [0, 0, -13541, 29838], [0, 0, -6757, 32063], [-96, -72, -6986, 32013], [0, 0, -12676, 30216], [0, 0, -6431, 32130], [-399, -303, -6057, 32198], [0, 0, -12147, 30432], [0, 0, -6221, 32171]] },
    // 162 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.0603471, 0.0355484, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3911, -12813, -3551, 29692], [0, 0, -10638, 30992], [0, 0, -3769, 32549], [99, -89, -7820, 31820], [0, 0, -13159, 30008], [0, 0, -6515, 32113], [68, 103, -8437, 31662], [0, 0, -13541, 29838], [0, 0, -6757, 32063], [-96, -72, -6986, 32013], [0, 0, -12676, 30216], [0, 0, -6431, 32130], [-399, -303, -6057, 32198], [0, 0, -12147, 30432], [0, 0, -6221, 32171]] },
    // 163 pack
    HandFit { centre: [-0.0011000, 0.0000000, -0.0800000], offset: [0.0267384, 0.0463807, 0.0014929], axes: [-2, -1, 3], mirror: 1,
        joints: [[2989, -217, -8290, 31559], [0, 0, -5876, 32236], [0, 0, -3778, 32548], [71, 152, 1697, 32723], [0, 0, -5946, 32223], [0, 0, -3370, 32593], [-261, -609, 1519, 32725], [0, 0, -7285, 31947], [0, 0, -3799, 32546], [-3389, -2814, 1924, 32413], [0, 0, -9631, 31320], [0, 0, -4335, 32479], [3953, 3235, -16821, 27652], [0, 0, -22427, 23889], [0, 0, -8126, 31744]] },
    // 164 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.0617498, 0.0363208, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3991, -13041, -3584, 29578], [0, 0, -10382, 31079], [0, 0, -4212, 32495], [27, 12, -7584, 31877], [0, 0, -12835, 30149], [0, 0, -6358, 32144], [73, 98, -8191, 31726], [0, 0, -13247, 29970], [0, 0, -6601, 32095], [-79, -62, -6758, 32062], [0, 0, -12388, 30335], [0, 0, -6265, 32163], [-370, -288, -5824, 32242], [0, 0, -11858, 30546], [0, 0, -6057, 32202]] },
    // 165 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.0617498, 0.0363208, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3991, -13041, -3584, 29578], [0, 0, -10382, 31079], [0, 0, -4212, 32495], [27, 12, -7584, 31877], [0, 0, -12835, 30149], [0, 0, -6358, 32144], [73, 98, -8191, 31726], [0, 0, -13247, 29970], [0, 0, -6601, 32095], [-79, -62, -6758, 32062], [0, 0, -12388, 30335], [0, 0, -6265, 32163], [-370, -288, -5824, 32242], [0, 0, -11858, 30546], [0, 0, -6057, 32202]] },
    // 166 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.0617498, 0.0363208, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3991, -13041, -3584, 29578], [0, 0, -10382, 31079], [0, 0, -4212, 32495], [27, 12, -7584, 31877], [0, 0, -12835, 30149], [0, 0, -6358, 32144], [73, 98, -8191, 31726], [0, 0, -13247, 29970], [0, 0, -6601, 32095], [-79, -62, -6758, 32062], [0, 0, -12388, 30335], [0, 0, -6265, 32163], [-370, -288, -5824, 32242], [0, 0, -11858, 30546], [0, 0, -6057, 32202]] },
    // 167 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0958700], offset: [0.0619053, 0.0363535, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-4067, -13116, -2920, 29607], [0, 0, -10985, 30871], [0, 0, -5329, 32331], [32, 37, -7466, 31905], [0, 0, -12842, 30146], [0, 0, -6367, 32142], [99, 73, -8170, 31732], [0, 0, -13121, 30025], [0, 0, -6510, 32114], [-73, -58, -6723, 32070], [0, 0, -12256, 30389], [0, 0, -6181, 32179], [-353, -281, -5775, 32251], [0, 0, -11708, 30604], [0, 0, -5960, 32220]] },
    // 168 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0958700], offset: [0.0619053, 0.0363535, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-4067, -13116, -2920, 29607], [0, 0, -10985, 30871], [0, 0, -5329, 32331], [32, 37, -7466, 31905], [0, 0, -12842, 30146], [0, 0, -6367, 32142], [99, 73, -8170, 31732], [0, 0, -13121, 30025], [0, 0, -6510, 32114], [-73, -58, -6723, 32070], [0, 0, -12256, 30389], [0, 0, -6181, 32179], [-353, -281, -5775, 32251], [0, 0, -11708, 30604], [0, 0, -5960, 32220]] },
    // 169 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0958700], offset: [0.0619053, 0.0363535, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-4067, -13116, -2920, 29607], [0, 0, -10985, 30871], [0, 0, -5329, 32331], [32, 37, -7466, 31905], [0, 0, -12842, 30146], [0, 0, -6367, 32142], [99, 73, -8170, 31732], [0, 0, -13121, 30025], [0, 0, -6510, 32114], [-73, -58, -6723, 32070], [0, 0, -12256, 30389], [0, 0, -6181, 32179], [-353, -281, -5775, 32251], [0, 0, -11708, 30604], [0, 0, -5960, 32220]] },
    // 170 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.0603471, 0.0355484, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3911, -12813, -3551, 29692], [0, 0, -10638, 30992], [0, 0, -3769, 32549], [99, -89, -7820, 31820], [0, 0, -13159, 30008], [0, 0, -6515, 32113], [68, 103, -8437, 31662], [0, 0, -13541, 29838], [0, 0, -6757, 32063], [-96, -72, -6986, 32013], [0, 0, -12676, 30216], [0, 0, -6431, 32130], [-399, -303, -6057, 32198], [0, 0, -12147, 30432], [0, 0, -6221, 32171]] },
    // 171 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0684100], offset: [0.0603471, 0.0355484, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3911, -12813, -3551, 29692], [0, 0, -10638, 30992], [0, 0, -3769, 32549], [99, -89, -7820, 31820], [0, 0, -13159, 30008], [0, 0, -6515, 32113], [68, 103, -8437, 31662], [0, 0, -13541, 29838], [0, 0, -6757, 32063], [-96, -72, -6986, 32013], [0, 0, -12676, 30216], [0, 0, -6431, 32130], [-399, -303, -6057, 32198], [0, 0, -12147, 30432], [0, 0, -6221, 32171]] },
    // 172 pack
    HandFit { centre: [0.0210000, 0.0000000, -0.0880000], offset: [0.0255158, 0.0494865, 0.0200000], axes: [-2, -1, 3], mirror: 1,
        joints: [[2968, -812, -8314, 31545], [0, 0, -5752, 32258], [0, 0, -3979, 32524], [48, 128, 54, 32767], [0, 0, -3103, 32620], [0, 0, -2058, 32702], [-5, -16, -1104, 32748], [0, 0, -2694, 32656], [0, 0, -1975, 32707], [-242, -333, -2290, 32684], [0, 0, -817, 32757], [0, 0, -1411, 32737], [3942, 5169, -9568, 30657], [0, 0, 0, 32767], [0, 0, -1673, 32724]] },
    // 173 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0070000], offset: [0.0228417, 0.0378399, -0.0106375], axes: [2, -3, 1], mirror: 0,
        joints: [[2424, -5470, 4327, 31924], [0, 0, -2527, 32669], [0, 0, -1495, 32733], [270, -336, -5481, 32302], [0, 0, -7557, 31884], [0, 0, -3577, 32571], [92, 124, -5210, 32350], [0, 0, -7378, 31925], [0, 0, -3475, 32582], [-1, 300, -3678, 32559], [0, 0, -6501, 32116], [0, 0, -3110, 32619], [-75, 842, -2876, 32630], [0, 0, -6047, 32204], [0, 0, -2941, 32635]] },
    // 174 bar
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.0338869, 0.0363188, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-958, -6126, 632, 32169], [0, 0, -13588, 29817], [0, 0, -14433, 29417], [-5, 7, -9040, 31495], [0, 0, -16856, 28099], [0, 0, -8998, 31507], [-96, -50, -9480, 31365], [0, 0, -17678, 27589], [0, 0, -9423, 31383], [-1310, -640, -6899, 31999], [0, 0, -17116, 27942], [0, 0, -9324, 31412], [-1645, -408, -10416, 31021], [0, 0, -23072, 23267], [0, 0, -12808, 30160]] },
    // 175 bar
    HandFit { centre: [-0.0185700, 0.0001300, 0.0181300], offset: [0.0399017, 0.0359965, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-1371, -8237, -2101, 31615], [0, 0, -13565, 29827], [0, 0, -8889, 31538], [57, 37, -9429, 31381], [0, 0, -15912, 28644], [0, 0, -8293, 31700], [40, 22, -10092, 31174], [0, 0, -16283, 28435], [0, 0, -8515, 31641], [-181, -107, -8538, 31635], [0, 0, -15063, 29100], [0, 0, -7978, 31781], [-1029, -724, -6705, 32049], [0, 0, -13768, 29734], [0, 0, -7380, 31925]] },
    // 176 bar
    HandFit { centre: [-0.0185800, 0.0001300, 0.0181300], offset: [0.0399016, 0.0359965, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-1371, -8237, -2101, 31615], [0, 0, -13565, 29827], [0, 0, -8889, 31538], [57, 37, -9429, 31381], [0, 0, -15912, 28644], [0, 0, -8293, 31700], [40, 22, -10092, 31174], [0, 0, -16283, 28435], [0, 0, -8515, 31641], [-181, -107, -8538, 31635], [0, 0, -15063, 29100], [0, 0, -7978, 31781], [-1029, -724, -6705, 32049], [0, 0, -13768, 29734], [0, 0, -7380, 31925]] },
    // 177 bar
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.0338869, 0.0363188, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-958, -6126, 632, 32169], [0, 0, -13588, 29817], [0, 0, -14433, 29417], [-5, 7, -9040, 31495], [0, 0, -16856, 28099], [0, 0, -8998, 31507], [-96, -50, -9480, 31365], [0, 0, -17678, 27589], [0, 0, -9423, 31383], [-1310, -640, -6899, 31999], [0, 0, -17116, 27942], [0, 0, -9324, 31412], [-1645, -408, -10416, 31021], [0, 0, -23072, 23267], [0, 0, -12808, 30160]] },
    // 178 bar
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.0338869, 0.0363188, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-958, -6126, 632, 32169], [0, 0, -13588, 29817], [0, 0, -14433, 29417], [-5, 7, -9040, 31495], [0, 0, -16856, 28099], [0, 0, -8998, 31507], [-96, -50, -9480, 31365], [0, 0, -17678, 27589], [0, 0, -9423, 31383], [-1310, -640, -6899, 31999], [0, 0, -17116, 27942], [0, 0, -9324, 31412], [-1645, -408, -10416, 31021], [0, 0, -23072, 23267], [0, 0, -12808, 30160]] },
    // 179 bar
    HandFit { centre: [0.0003300, 0.0000600, 0.0180100], offset: [0.0530546, 0.0321661, -0.0074171], axes: [3, 1, -2], mirror: 2,
        joints: [[-2140, -11740, -3505, 30315], [0, 0, -9584, 31334], [0, 0, -8852, 31549], [33, 20, -8836, 31553], [0, 0, -15025, 29119], [0, 0, -7712, 31847], [62, 37, -9370, 31398], [0, 0, -15385, 28931], [0, 0, -7895, 31802], [-204, -123, -7824, 31818], [0, 0, -14572, 29349], [0, 0, -7584, 31877], [-683, -450, -6852, 32032], [0, 0, -14269, 29497], [0, 0, -7513, 31894]] },
    // 180 palm
    HandFit { centre: [0.0000000, 0.0015000, 0.0072900], offset: [0.0283886, 0.0373184, -0.0014213], axes: [2, -3, 1], mirror: 1,
        joints: [[3109, -1, -2599, 32515], [0, 0, -7374, 31927], [0, 0, -1737, 32721], [78, -508, -3183, 32608], [0, 0, -6150, 32185], [0, 0, -2838, 32644], [60, 175, -3264, 32604], [0, 0, -6236, 32168], [0, 0, -2883, 32640], [-3, 336, -2720, 32652], [0, 0, -5855, 32240], [0, 0, -2779, 32649], [-123, 700, -2443, 32668], [0, 0, -5707, 32266], [0, 0, -2788, 32648]] },
    // 181 palm
    HandFit { centre: [0.0000000, 0.0015000, 0.0072900], offset: [0.0283886, 0.0373184, -0.0014213], axes: [2, -3, 1], mirror: 1,
        joints: [[3109, -1, -2599, 32515], [0, 0, -7374, 31927], [0, 0, -1737, 32721], [78, -508, -3183, 32608], [0, 0, -6150, 32185], [0, 0, -2838, 32644], [60, 175, -3264, 32604], [0, 0, -6236, 32168], [0, 0, -2883, 32640], [-3, 336, -2720, 32652], [0, 0, -5855, 32240], [0, 0, -2779, 32649], [-123, 700, -2443, 32668], [0, 0, -5707, 32266], [0, 0, -2788, 32648]] },
    // 182 palm
    HandFit { centre: [0.0000000, 0.0015000, 0.0072900], offset: [0.0283886, 0.0373184, -0.0014213], axes: [2, -3, 1], mirror: 1,
        joints: [[3109, -1, -2599, 32515], [0, 0, -7374, 31927], [0, 0, -1737, 32721], [78, -508, -3183, 32608], [0, 0, -6150, 32185], [0, 0, -2838, 32644], [60, 175, -3264, 32604], [0, 0, -6236, 32168], [0, 0, -2883, 32640], [-3, 336, -2720, 32652], [0, 0, -5855, 32240], [0, 0, -2779, 32649], [-123, 700, -2443, 32668], [0, 0, -5707, 32266], [0, 0, -2788, 32648]] },
    // 183 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0069500], offset: [0.0319002, 0.0301985, -0.0008004], axes: [2, -3, 1], mirror: 0,
        joints: [[962, 1144, 5920, 32193], [0, 0, -3492, 32580], [0, 0, -1595, 32728], [69, -579, -3230, 32602], [0, 0, -5745, 32259], [0, 0, -2681, 32657], [46, 183, -3910, 32532], [0, 0, -6135, 32187], [0, 0, -2793, 32648], [18, 338, -2793, 32646], [0, 0, -5677, 32271], [0, 0, -2740, 32652], [-82, 786, -2609, 32653], [0, 0, -5648, 32277], [0, 0, -2789, 32648]] },
    // 184 pack
    HandFit { centre: [0.0486503, 0.0000000, -0.0914700], offset: [0.0265436, 0.0356273, 0.0089578], axes: [-2, -1, 3], mirror: 1,
        joints: [[5723, -5954, -5142, 31290], [0, 0, -11754, 30586], [0, 0, -3610, 32568], [206, 226, 1577, 32728], [0, 0, -5873, 32236], [0, 0, -3271, 32603], [57, 141, 400, 32764], [0, 0, -6265, 32163], [0, 0, -3520, 32577], [89, 394, -131, 32764], [0, 0, -6460, 32124], [0, 0, -3646, 32564], [-181, -301, -2507, 32669], [0, 0, -7869, 31808], [0, 0, -4313, 32482]] },
    // 185 pack
    HandFit { centre: [0.0486503, 0.0000000, -0.0914700], offset: [0.0265436, 0.0356273, 0.0089578], axes: [-2, -1, 3], mirror: 1,
        joints: [[5723, -5954, -5142, 31290], [0, 0, -11754, 30586], [0, 0, -3610, 32568], [206, 226, 1577, 32728], [0, 0, -5873, 32236], [0, 0, -3271, 32603], [57, 141, 400, 32764], [0, 0, -6265, 32163], [0, 0, -3520, 32577], [89, 394, -131, 32764], [0, 0, -6460, 32124], [0, 0, -3646, 32564], [-181, -301, -2507, 32669], [0, 0, -7869, 31808], [0, 0, -4313, 32482]] },
    // 186 bar
    HandFit { centre: [-0.0185600, 0.0001300, 0.0181300], offset: [0.0399017, 0.0359964, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-1371, -8237, -2101, 31615], [0, 0, -13565, 29827], [0, 0, -8889, 31538], [57, 37, -9429, 31381], [0, 0, -15912, 28644], [0, 0, -8293, 31700], [40, 22, -10092, 31174], [0, 0, -16283, 28435], [0, 0, -8515, 31641], [-181, -107, -8538, 31635], [0, 0, -15063, 29100], [0, 0, -7978, 31781], [-1029, -724, -6705, 32049], [0, 0, -13768, 29734], [0, 0, -7380, 31925]] },
    // 187 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0700000], offset: [0.0437751, 0.0284031, -0.0065367], axes: [1, -2, 3], mirror: 1,
        joints: [[-3028, -8871, -2531, 31295], [0, 0, -13065, 30050], [0, 0, -7032, 32004], [-41, 97, -10707, 30968], [0, 0, -17094, 27955], [0, 0, -8908, 31533], [91, 125, -11227, 30783], [0, 0, -17313, 27820], [0, 0, -8935, 31525], [-121, -58, -9782, 31272], [0, 0, -16375, 28382], [0, 0, -8549, 31632], [-668, -380, -8732, 31573], [0, 0, -15719, 28750], [0, 0, -8250, 31711]] },
    // 188 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0700000], offset: [0.0402837, 0.0315015, 0.0001611], axes: [1, -2, 3], mirror: 1,
        joints: [[-2275, -8009, -2286, 31609], [0, 0, -13588, 29817], [0, 0, -7046, 32001], [4, 123, -10180, 31145], [0, 0, -17005, 28009], [0, 0, -8901, 31535], [149, 188, -10775, 30944], [0, 0, -17314, 27819], [0, 0, -9082, 31483], [-131, -67, -9451, 31374], [0, 0, -16129, 28523], [0, 0, -8525, 31639], [-881, -492, -7959, 31770], [0, 0, -14989, 29138], [0, 0, -7963, 31785]] },
    // 189 pack
    HandFit { centre: [0.0486503, 0.0000000, -0.0914700], offset: [0.0265436, 0.0356273, 0.0089578], axes: [-2, -1, 3], mirror: 1,
        joints: [[5723, -5954, -5142, 31290], [0, 0, -11754, 30586], [0, 0, -3610, 32568], [206, 226, 1577, 32728], [0, 0, -5873, 32236], [0, 0, -3271, 32603], [57, 141, 400, 32764], [0, 0, -6265, 32163], [0, 0, -3520, 32577], [89, 394, -131, 32764], [0, 0, -6460, 32124], [0, 0, -3646, 32564], [-181, -301, -2507, 32669], [0, 0, -7869, 31808], [0, 0, -4313, 32482]] },
    // 190 bar
    HandFit { centre: [-0.0126400, 0.0000700, 0.0118500], offset: [0.0339927, 0.0356417, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-1416, -6519, 1511, 32045], [0, 0, -13587, 29817], [0, 0, -15114, 29073], [-93, -41, -9733, 31288], [0, 0, -15876, 28664], [0, 0, -8382, 31677], [-112, -55, -9989, 31207], [0, 0, -16938, 28050], [0, 0, -8946, 31522], [-1022, -823, -7581, 31851], [0, 0, -16338, 28403], [0, 0, -8669, 31599], [-1603, -349, -10719, 30921], [0, 0, -23140, 23200], [0, 0, -12458, 30306]] },
    // 191 palm
    HandFit { centre: [0.0002000, 0.0000700, 0.0118500], offset: [0.0347843, 0.0264647, -0.0026372], axes: [2, -3, 1], mirror: 1,
        joints: [[6084, -3559, -4179, 31726], [0, 0, -6750, 32064], [0, 0, -1566, 32730], [123, -363, -2025, 32702], [0, 0, -4889, 32400], [0, 0, -2322, 32685], [13, 80, -2075, 32701], [0, 0, -4961, 32389], [0, 0, -2361, 32682], [-24, 238, -1749, 32719], [0, 0, -4830, 32409], [0, 0, -2358, 32682], [-96, 622, -1707, 32716], [0, 0, -4792, 32415], [0, 0, -2347, 32683]] },
    // 192 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0957600], offset: [0.0626129, 0.0370046, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3404, -13301, -3525, 29542], [0, 0, -9468, 31369], [0, 0, -5610, 32283], [8, 3, -7443, 31911], [0, 0, -12643, 30229], [0, 0, -6264, 32163], [100, 74, -8123, 31744], [0, 0, -12990, 30082], [0, 0, -6441, 32128], [-62, -49, -6691, 32076], [0, 0, -12152, 30430], [0, 0, -6120, 32190], [-354, -283, -5688, 32266], [0, 0, -11588, 30649], [0, 0, -5894, 32232]] },
    // 193 pack
    HandFit { centre: [-0.0414995, -0.0006100, -0.0834800], offset: [0.0287096, 0.0391469, 0.0023637], axes: [2, 1, 3], mirror: 1,
        joints: [[2538, -4562, -7224, 31532], [0, 0, -7173, 31972], [0, 0, -5147, 32360], [296, 231, 1265, 32740], [0, 0, -5771, 32255], [0, 0, -3276, 32603], [-13, 3, 383, 32765], [0, 0, -6179, 32179], [0, 0, -3517, 32578], [-72, -128, 646, 32760], [0, 0, -6023, 32209], [0, 0, -3466, 32583], [-3, 26, -498, 32763], [0, 0, -6601, 32095], [0, 0, -3725, 32555]] },
    // 194 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0496200], offset: [0.0712326, 0.0406685, 0.0008007], axes: [1, -2, 3], mirror: 1,
        joints: [[-3839, -14806, -3253, 28795], [0, 0, -9078, 31484], [0, 0, -5404, 32318], [12, 6, -6154, 32184], [0, 0, -11143, 30814], [0, 0, -5484, 32305], [83, 72, -6897, 32033], [0, 0, -11551, 30663], [0, 0, -5690, 32269], [-85, -74, -5549, 32294], [0, 0, -10797, 30937], [0, 0, -5406, 32318], [-191, -174, -4886, 32400], [0, 0, -10444, 31058], [0, 0, -5281, 32339]] },
    // 195 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0931900], offset: [0.0683213, 0.0330397, -0.0184817], axes: [1, -2, 3], mirror: 1,
        joints: [[4860, 15523, 2626, -28323], [0, 0, -9368, 31399], [0, 0, -6285, 32159], [13, -2, -7156, 31976], [0, 0, -11917, 30523], [0, 0, -5847, 32241], [96, 78, -7614, 31870], [0, 0, -12160, 30427], [0, 0, -5979, 32217], [-35, -31, -6190, 32177], [0, 0, -11316, 30751], [0, 0, -5648, 32277], [-297, -265, -5151, 32357], [0, 0, -10707, 30968], [0, 0, -5398, 32319]] },
    // 196 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1002100], offset: [0.0601990, 0.0366958, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3527, -12877, -3129, 29760], [0, 0, -10566, 31017], [0, 0, -5660, 32274], [40, 32, -7379, 31925], [0, 0, -13137, 30018], [0, 0, -6553, 32105], [93, 67, -8052, 31762], [0, 0, -13496, 29858], [0, 0, -6751, 32064], [-95, -82, -6551, 32105], [0, 0, -12680, 30214], [0, 0, -6476, 32121], [-421, -326, -5580, 32284], [0, 0, -12066, 30465], [0, 0, -6190, 32177]] },
    // 197 pack
    HandFit { centre: [-0.0558453, -0.0000000, -0.0760500], offset: [0.0311466, 0.0348416, 0.0073363], axes: [2, 1, 3], mirror: 1,
        joints: [[709, -4745, -6929, 31665], [0, 0, -6296, 32156], [0, 0, -6599, 32096], [223, 189, 1510, 32731], [0, 0, -5640, 32278], [0, 0, -3180, 32612], [-6, -23, 729, 32759], [0, 0, -5824, 32245], [0, 0, -3296, 32601], [-84, -144, 727, 32759], [0, 0, -5852, 32240], [0, 0, -3369, 32593], [21, 43, -843, 32756], [0, 0, -6703, 32074], [0, 0, -3765, 32550]] },
    // 198 pack
    HandFit { centre: [0.0613994, 0.0000000, -0.0619400], offset: [0.0259603, 0.0346223, -0.0116825], axes: [-2, 1, -3], mirror: 1,
        joints: [[-5181, 421, -7679, 31428], [0, 0, -1, 32767], [0, 0, -15104, 29078], [197, 436, 2260, 32685], [0, 0, -6953, 32021], [0, 0, -3763, 32550], [-5, -19, 1217, 32744], [0, 0, -6657, 32084], [0, 0, -3683, 32559], [-184, -203, 1027, 32750], [0, 0, -6404, 32135], [0, 0, -3648, 32563], [-4, 0, -629, 32761], [0, 0, -7107, 31987], [0, 0, -3956, 32527]] },
    // 199 bar
    HandFit { centre: [-0.0130100, 0.0000000, 0.0056000], offset: [0.0184224, 0.0396397, 0.0214226], axes: [3, 2, 1], mirror: 1,
        joints: [[11408, -6583, -3895, 29749], [0, 0, -13588, 29817], [0, 0, -15130, 29065], [-786, -469, -11299, 30744], [0, 0, -22791, 23543], [0, 0, -13512, 29851], [-437, -187, -10959, 30877], [0, 0, 23221, -23118], [0, 0, -13856, 29693], [-1109, -538, -7246, 31932], [0, 0, -21821, 24444], [0, 0, -12308, 30367], [-335, 20, -4842, 32406], [0, 0, -17846, 27481], [0, 0, -10106, 31170]] },
    // 200 palm
    HandFit { centre: [0.0000000, -0.0019400, 0.0150000], offset: [0.0316304, 0.0339490, 0.0075652], axes: [2, -3, 1], mirror: 1,
        joints: [[2550, -1184, -297, 32645], [0, 0, -5902, 32231], [0, 0, -1937, 32710], [183, -315, -3211, 32607], [0, 0, -5899, 32232], [0, 0, -2726, 32653], [79, 216, -3346, 32595], [0, 0, -5927, 32227], [0, 0, -2737, 32652], [-49, 194, -2850, 32642], [0, 0, -5644, 32277], [0, 0, -2676, 32658], [-127, 682, -2617, 32655], [0, 0, -5556, 32293], [0, 0, -2688, 32657]] },
    // 201 palm
    HandFit { centre: [-0.0004400, -0.0002200, 0.0036100], offset: [0.0147049, 0.0295769, 0.0121146], axes: [2, -3, 1], mirror: 1,
        joints: [[2103, -1646, -6853, 31931], [0, 0, -9158, 31461], [0, 0, -2358, 32682], [352, -150, -4389, 32469], [0, 0, -8970, 31515], [0, 0, -4125, 32506], [26, 114, -4331, 32479], [0, 0, -8883, 31540], [0, 0, -4056, 32515], [-185, -41, -3558, 32573], [0, 0, -8103, 31749], [0, 0, -3778, 32548], [-241, 489, -3237, 32602], [0, 0, -7620, 31869], [0, 0, -3602, 32568]] },
    // 202 palm
    HandFit { centre: [-0.0008000, -0.0021000, 0.0036100], offset: [0.0234974, 0.0228370, 0.0130654], axes: [2, -3, 1], mirror: 1,
        joints: [[3887, -1499, -4830, 32140], [0, 0, -7475, 31903], [0, 0, -2220, 32692], [197, -332, -5700, 32265], [0, 0, -9503, 31359], [0, 0, -4373, 32474], [22, -33, -5768, 32255], [0, 0, -9430, 31381], [0, 0, -4335, 32479], [-181, -124, -5022, 32379], [0, 0, -8536, 31636], [0, 0, -3896, 32535], [-234, 571, -4586, 32439], [0, 0, -7971, 31783], [0, 0, -3676, 32560]] },
    // 203 palm
    HandFit { centre: [-0.0008000, -0.0021000, 0.0036100], offset: [0.0234974, 0.0228370, 0.0130654], axes: [2, -3, 1], mirror: 1,
        joints: [[3887, -1499, -4830, 32140], [0, 0, -7475, 31903], [0, 0, -2220, 32692], [197, -332, -5700, 32265], [0, 0, -9503, 31359], [0, 0, -4373, 32474], [22, -33, -5768, 32255], [0, 0, -9430, 31381], [0, 0, -4335, 32479], [-181, -124, -5022, 32379], [0, 0, -8536, 31636], [0, 0, -3896, 32535], [-234, 571, -4586, 32439], [0, 0, -7971, 31783], [0, 0, -3676, 32560]] },
    // 204 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0355200], offset: [0.0642105, 0.0406425, -0.0047871], axes: [1, -2, 3], mirror: 1,
        joints: [[-3106, -13142, -4827, 29462], [0, 0, -7223, 31961], [0, 0, -5290, 32337], [121, 101, -6822, 32049], [0, 0, -11746, 30589], [0, 0, -5769, 32255], [-29, -18, -8047, 31763], [0, 0, -12482, 30297], [0, 0, -6132, 32188], [-137, -34, -7288, 31946], [0, 0, -12111, 30447], [0, 0, -6044, 32205], [90, 56, -7588, 31876], [0, 0, -12240, 30395], [0, 0, -6118, 32191]] },
    // 205 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0145600], offset: [0.0668988, 0.0411560, -0.0125332], axes: [1, -2, 3], mirror: 1,
        joints: [[-3409, -13690, -4221, 29271], [0, 0, -8095, 31751], [0, 0, -4955, 32390], [128, 140, -6613, 32092], [0, 0, -11446, 30703], [0, 0, -5611, 32283], [-233, -190, -8039, 31764], [0, 0, -12262, 30386], [0, 0, -6028, 32208], [-51, -47, -8179, 31730], [0, 0, -12092, 30454], [0, 0, -5999, 32213], [82, 3, -10673, 30980], [0, 0, -13007, 30075], [0, 0, -6404, 32135]] },
    // 206 palm
    HandFit { centre: [-0.0008000, -0.0021000, 0.0036100], offset: [0.0234974, 0.0228370, 0.0130654], axes: [2, -3, 1], mirror: 1,
        joints: [[3887, -1499, -4830, 32140], [0, 0, -7475, 31903], [0, 0, -2220, 32692], [197, -332, -5700, 32265], [0, 0, -9503, 31359], [0, 0, -4373, 32474], [22, -33, -5768, 32255], [0, 0, -9430, 31381], [0, 0, -4335, 32479], [-181, -124, -5022, 32379], [0, 0, -8536, 31636], [0, 0, -3896, 32535], [-234, 571, -4586, 32439], [0, 0, -7971, 31783], [0, 0, -3676, 32560]] },
    // 207 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1306300], offset: [0.0705626, 0.0386091, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3929, -14747, -3726, 28755], [0, 0, -8829, 31555], [0, 0, -4829, 32409], [-111, 104, -6768, 32060], [0, 0, -11438, 30706], [0, 0, -5567, 32291], [53, 121, -7400, 31920], [0, 0, -11889, 30534], [0, 0, -5831, 32244], [-57, -48, -6041, 32205], [0, 0, -11159, 30808], [0, 0, -5573, 32290], [-237, -210, -5259, 32341], [0, 0, -10756, 30951], [0, 0, -5429, 32314]] },
    // 208 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0314800], offset: [0.0664080, 0.0409836, 0.0000998], axes: [1, -2, 3], mirror: 1,
        joints: [[-2858, -13558, -3903, 29436], [0, 0, -8284, 31702], [0, 0, -5554, 32293], [26, 13, -6382, 32140], [0, 0, -11759, 30584], [0, 0, -5869, 32237], [-23, -22, -7429, 31914], [0, 0, -12393, 30333], [0, 0, -6155, 32184], [-130, -117, -6013, 32210], [0, 0, -11461, 30697], [0, 0, -5815, 32247], [15, 13, -6469, 32122], [0, 0, -11773, 30579], [0, 0, -5981, 32216]] },
    // 209 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0883600], offset: [0.0515027, 0.0227920, -0.0203954], axes: [1, -2, 3], mirror: 1,
        joints: [[-4340, -14490, 3588, 28845], [0, 0, -13588, 29817], [0, 0, -13859, 29692], [-167, -119, -7044, 32000], [0, 0, -14754, 29257], [0, 0, -7811, 31822], [-372, -102, -5871, 32234], [0, 0, -14539, 29365], [0, 0, -7970, 31783], [-2555, -1773, -2756, 32502], [0, 0, -14530, 29370], [0, 0, -8030, 31768], [-1514, -801, -2716, 32609], [0, 0, -15002, 29131], [0, 0, -8274, 31705]] },
    // 210 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1138400], offset: [0.0655993, 0.0348058, -0.0045191], axes: [1, -2, 3], mirror: 1,
        joints: [[-3750, -14099, -3779, 29096], [0, 0, -8548, 31632], [0, 0, -5743, 32260], [21, 10, -7837, 31816], [0, 0, -12436, 30315], [0, 0, -6085, 32197], [109, 83, -8292, 31700], [0, 0, -12659, 30223], [0, 0, -6203, 32175], [-18, -15, -6878, 32037], [0, 0, -11843, 30552], [0, 0, -5891, 32233], [-222, -183, -5952, 32221], [0, 0, -11320, 30749], [0, 0, -5689, 32269]] },
    // 211 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0927800], offset: [0.0681442, 0.0400773, 0.0045516], axes: [1, -2, 3], mirror: 1,
        joints: [[-3897, -14197, -3304, 29086], [0, 0, -9446, 31376], [0, 0, -5686, 32270], [53, 9, -6308, 32154], [0, 0, -11432, 30708], [0, 0, -5622, 32281], [95, 81, -7071, 31995], [0, 0, -11844, 30552], [0, 0, -5836, 32243], [-62, -55, -5647, 32277], [0, 0, -10992, 30868], [0, 0, -5504, 32301], [-308, -284, -4679, 32428], [0, 0, -10436, 31061], [0, 0, -5279, 32339]] },
    // 212 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1139700], offset: [0.0655599, 0.0482647, 0.0000001], axes: [1, -2, 3], mirror: 1,
        joints: [[-2868, -12924, -2230, 29891], [0, 0, -11535, 30669], [0, 0, -6948, 32022], [51, 16, -4863, 32404], [0, 0, -10004, 31203], [0, 0, -5027, 32379], [88, 81, -5879, 32235], [0, 0, -10839, 30923], [0, 0, -5391, 32321], [-195, -210, -3839, 32540], [0, 0, -9887, 31240], [0, 0, -5070, 32372], [-381, -402, -2948, 32629], [0, 0, -9614, 31325], [0, 0, -5009, 32382]] },
    // 213 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1027500], offset: [0.0623038, 0.0366475, -0.0065265], axes: [1, -2, 3], mirror: 1,
        joints: [[-3533, -14212, -2866, 29172], [0, 0, -10122, 31164], [0, 0, -7300, 31943], [64, 50, -7222, 31961], [0, 0, -12086, 30457], [0, 0, -5937, 32225], [110, 88, -7191, 31968], [0, 0, -11998, 30491], [0, 0, -5909, 32230], [-73, -70, -5373, 32323], [0, 0, -10880, 30908], [0, 0, -5474, 32306], [-470, -474, -3824, 32536], [0, 0, -9969, 31214], [0, 0, -5082, 32371]] },
    // 214 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0327400], offset: [0.0739229, 0.0460814, -0.0023453], axes: [1, -2, 3], mirror: 1,
        joints: [[-2785, -14334, -3564, 29116], [0, 0, -8483, 31650], [0, 0, -5767, 32256], [81, 23, -4925, 32395], [0, 0, -10036, 31192], [0, 0, -4970, 32388], [29, 27, -5930, 32226], [0, 0, -10696, 30972], [0, 0, -5294, 32336], [-217, -209, -4551, 32448], [0, 0, -9954, 31218], [0, 0, -5039, 32377], [-52, -77, -5646, 32277], [0, 0, -10586, 31010], [0, 0, -5344, 32328]] },
    // 215 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0348400], offset: [0.0652696, 0.0375153, -0.0142889], axes: [1, -2, 3], mirror: 1,
        joints: [[-3804, -13930, -3641, 29188], [0, 0, -8994, 31508], [0, 0, -5389, 32321], [10, 8, -6664, 32082], [0, 0, -11674, 30617], [0, 0, -5736, 32261], [-71, -85, -7503, 31896], [0, 0, -12152, 30430], [0, 0, -5984, 32216], [5, 18, -6869, 32039], [0, 0, -11764, 30582], [0, 0, -5871, 32237], [6, -23, -7835, 31816], [0, 0, -12267, 30384], [0, 0, -6120, 32190]] },
    // 216 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1306400], offset: [0.0664124, 0.0381859, -0.0061412], axes: [1, -2, 3], mirror: 1,
        joints: [[-4041, -13930, -3414, 29183], [0, 0, -8993, 31509], [0, 0, -6093, 32195], [-27, -20, -6974, 32016], [0, 0, -11659, 30623], [0, 0, -5715, 32265], [106, 84, -7686, 31852], [0, 0, -12089, 30456], [0, 0, -5910, 32230], [-42, -36, -6209, 32173], [0, 0, -11272, 30767], [0, 0, -5620, 32281], [-284, -252, -5208, 32348], [0, 0, -10721, 30963], [0, 0, -5408, 32318]] },
    // 217 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0780000], offset: [0.0441663, 0.0252329, -0.0025987], axes: [2, 1, 3], mirror: 1,
        joints: [[4978, -5094, 3952, 31738], [0, 0, -13577, 29822], [0, 0, -4430, 32466], [-17, -21, -10006, 31202], [0, 0, -16145, 28514], [0, 0, -8356, 31684], [40, 69, -10187, 31143], [0, 0, -16294, 28428], [0, 0, -8472, 31653], [-108, -58, -8962, 31517], [0, 0, -15331, 28959], [0, 0, -8032, 31767], [-783, -489, -7319, 31926], [0, 0, -14063, 29596], [0, 0, -7447, 31910]] },
    // 218 pack
    HandFit { centre: [-0.0262229, 0.0000000, 0.0505300], offset: [0.0274568, 0.0383867, 0.0004571], axes: [2, 1, 3], mirror: 1,
        joints: [[4280, -5391, -5975, 31474], [0, 0, -9529, 31351], [0, 0, -5248, 32344], [108, 208, 73, 32766], [0, 0, -8274, 31705], [0, 0, -4491, 32458], [47, 300, -1487, 32732], [0, 0, -9317, 31415], [0, 0, -4872, 32403], [-255, -406, 32, 32763], [0, 0, -7646, 31863], [0, 0, -4256, 32489], [5, 13, -1399, 32737], [0, 0, -8103, 31749], [0, 0, -4427, 32467]] },
    // 219 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0540000], offset: [0.0394382, 0.0243309, -0.0173969], axes: [1, -2, 3], mirror: 0,
        joints: [[-3258, -8265, -1647, 31497], [0, 0, -13588, 29817], [0, 0, -9627, 31321], [-142, -69, -11542, 30666], [0, 0, -18072, 27333], [0, 0, -9428, 31381], [244, 108, -11906, 30526], [0, 0, -18169, 27269], [0, 0, -9494, 31361], [-98, -42, -10615, 31000], [0, 0, -17153, 27919], [0, 0, -9028, 31499], [-716, -332, -9382, 31385], [0, 0, -16403, 28366], [0, 0, -8702, 31590]] },
    // 220 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0540000], offset: [0.0384890, 0.0337667, -0.0007618], axes: [1, -2, 3], mirror: 0,
        joints: [[-550, -8489, -2638, 31533], [0, 0, -12510, 30285], [0, 0, -6950, 32022], [-7, 0, -10218, 31133], [0, 0, -16790, 28139], [0, 0, -8805, 31562], [95, 62, -10730, 30960], [0, 0, -17027, 27996], [0, 0, -8947, 31522], [-128, -54, -9532, 31349], [0, 0, -16082, 28549], [0, 0, -8501, 31645], [-891, -458, -7834, 31801], [0, 0, -14926, 29170], [0, 0, -7977, 31781]] },
    // 221 pack
    HandFit { centre: [-0.0382228, 0.0000000, 0.0462400], offset: [0.0354541, 0.0385546, -0.0050201], axes: [2, 1, 3], mirror: 1,
        joints: [[2004, -6828, -8464, 30845], [0, 0, -3667, 32561], [0, 0, -4058, 32515], [172, 249, 1320, 32739], [0, 0, -5785, 32252], [0, 0, -3222, 32608], [-5, 11, 231, 32766], [0, 0, -6371, 32142], [0, 0, -3577, 32571], [-123, -202, 850, 32755], [0, 0, -6072, 32199], [0, 0, -3495, 32580], [-62, -219, -1814, 32716], [0, 0, -7467, 31905], [0, 0, -4112, 32508]] },
    // 222 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0930000], offset: [0.0392042, 0.0264464, 0.0014417], axes: [1, 2, -3], mirror: 0,
        joints: [[-3060, -6899, -3146, 31730], [0, 0, -12846, 30144], [0, 0, -7579, 31878], [-230, -64, -11970, 30502], [0, 0, -18395, 27117], [0, 0, -9602, 31328], [247, 135, -12447, 30309], [0, 0, -18565, 27000], [0, 0, -9672, 31307], [45, -32, -11656, 30624], [0, 0, -17693, 27579], [0, 0, -9315, 31415], [-120, -41, -11633, 30632], [0, 0, -17716, 27565], [0, 0, -9327, 31412]] },
    // 223 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0243400], offset: [0.0544129, 0.0355076, -0.0005666], axes: [1, -2, 3], mirror: 1,
        joints: [[-3393, -11614, -2904, 30312], [0, 0, -11652, 30625], [0, 0, -5487, 32304], [62, 49, -7945, 31789], [0, 0, -14069, 29593], [0, 0, -7122, 31984], [79, 52, -8636, 31608], [0, 0, -14392, 29437], [0, 0, -7303, 31943], [-186, -127, -7159, 31975], [0, 0, -13460, 29875], [0, 0, -6958, 32020], [-107, -81, -8240, 31714], [0, 0, -14027, 29613], [0, 0, -7216, 31963]] },
    // 224 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0243400], offset: [0.0544129, 0.0355076, -0.0005666], axes: [1, -2, 3], mirror: 1,
        joints: [[-3393, -11614, -2904, 30312], [0, 0, -11652, 30625], [0, 0, -5487, 32304], [62, 49, -7945, 31789], [0, 0, -14069, 29593], [0, 0, -7122, 31984], [79, 52, -8636, 31608], [0, 0, -14392, 29437], [0, 0, -7303, 31943], [-186, -127, -7159, 31975], [0, 0, -13460, 29875], [0, 0, -6958, 32020], [-107, -81, -8240, 31714], [0, 0, -14027, 29613], [0, 0, -7216, 31963]] },
    // 225 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0243400], offset: [0.0544129, 0.0355076, -0.0005666], axes: [1, -2, 3], mirror: 1,
        joints: [[-3393, -11614, -2904, 30312], [0, 0, -11652, 30625], [0, 0, -5487, 32304], [62, 49, -7945, 31789], [0, 0, -14069, 29593], [0, 0, -7122, 31984], [79, 52, -8636, 31608], [0, 0, -14392, 29437], [0, 0, -7303, 31943], [-186, -127, -7159, 31975], [0, 0, -13460, 29875], [0, 0, -6958, 32020], [-107, -81, -8240, 31714], [0, 0, -14027, 29613], [0, 0, -7216, 31963]] },
    // 226 tray
    HandFit { centre: [0.0000000, 0.0100000, 0.0760000], offset: [0.0352147, 0.0284206, -0.0010410], axes: [3, -1, 2], mirror: 0,
        joints: [[1047, 1457, 5776, 32204], [0, 0, -3389, 32591], [0, 0, -1675, 32724], [30, -631, -2836, 32638], [0, 0, -5588, 32287], [0, 0, -2655, 32659], [28, 151, -3620, 32566], [0, 0, -5958, 32221], [0, 0, -2749, 32651], [-3, 331, -2566, 32665], [0, 0, -5533, 32297], [0, 0, -2690, 32656], [-84, 775, -2424, 32668], [0, 0, -5530, 32297], [0, 0, -2742, 32652]] },
    // 301 round
    HandFit { centre: [-0.0259200, -0.0002600, 0.0320100], offset: [0.0359181, 0.0360906, 0.0036190], axes: [1, -2, 3], mirror: 1,
        joints: [[-1998, -11976, -5556, 29923], [0, 0, -6151, 32185], [0, 0, -7120, 31984], [88, 66, -9531, 31350], [0, 0, -14720, 29274], [0, 0, -7314, 31940], [172, -19, -9212, 31445], [0, 0, -14708, 29281], [0, 0, -7344, 31933], [-341, -360, -8813, 31556], [0, 0, -14198, 29531], [0, 0, -7152, 31977], [-335, -285, -11427, 30707], [0, 0, -15187, 29035], [0, 0, -7607, 31872]] },
    // 302 round
    HandFit { centre: [-0.0065100, 0.0003800, 0.0351700], offset: [0.0517087, 0.0263963, 0.0054930], axes: [1, -2, 3], mirror: 1,
        joints: [[-3407, -13205, -4141, 29505], [0, 0, -8771, 31571], [0, 0, -6553, 32105], [100, 71, -9948, 31220], [0, 0, -14617, 29326], [0, 0, -7197, 31967], [107, 66, -10167, 31149], [0, 0, -14724, 29273], [0, 0, -7269, 31950], [17, 16, -9362, 31401], [0, 0, -14133, 29562], [0, 0, -7056, 31998], [-256, -207, -10698, 30970], [0, 0, -14806, 29231], [0, 0, -7393, 31922]] },
    // 303 bar
    HandFit { centre: [-0.0063400, 0.0004200, 0.0170000], offset: [0.0407961, 0.0285687, -0.0082551], axes: [3, 2, 1], mirror: 1,
        joints: [[-2936, -8368, -891, 31531], [0, 0, -13588, 29817], [0, 0, -11502, 30682], [-102, -70, -10307, 31103], [0, 0, -16385, 28376], [0, 0, -8591, 31621], [26, 19, -10697, 30972], [0, 0, -16963, 28035], [0, 0, -8893, 31537], [-584, -258, -8985, 31505], [0, 0, -15939, 28629], [0, 0, -8319, 31693], [-2295, -480, -8487, 31562], [0, 0, -20248, 25762], [0, 0, -11394, 30722]] },
    // 400 wrap
    HandFit { centre: [0.0001000, -0.0004500, 0.1266075], offset: [0.0651929, 0.0461734, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-2575, -12422, -3042, 30058], [0, 0, -10404, 31072], [0, 0, -5557, 32292], [57, 55, -5459, 32309], [0, 0, -11228, 30783], [0, 0, -5701, 32267], [94, 141, -6619, 32091], [0, 0, -12041, 30474], [0, 0, -6014, 32210], [-209, -212, -4451, 32462], [0, 0, -10869, 30912], [0, 0, -5666, 32273], [-629, -565, -3262, 32593], [0, 0, -10082, 31177], [0, 0, -5263, 32342]] },
    // 401 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0517650], offset: [0.0640449, 0.0371404, 0.0002198], axes: [1, -2, 3], mirror: 1,
        joints: [[-2783, -13484, -4655, 29367], [0, 0, -7054, 31999], [0, 0, -5489, 32304], [-1, -11, -7608, 31871], [0, 0, -12413, 30325], [0, 0, -6085, 32197], [-31, -23, -8677, 31597], [0, 0, -13099, 30035], [0, 0, -6410, 32134], [-46, -15, -7666, 31858], [0, 0, -12492, 30292], [0, 0, -6207, 32174], [96, 59, -8028, 31768], [0, 0, -12643, 30230], [0, 0, -6308, 32154]] },
    // 402 pack
    HandFit { centre: [-0.0401256, 0.0059500, -0.1096500], offset: [0.0360002, 0.0330000, -0.0003086], axes: [2, 1, 3], mirror: 1,
        joints: [[10649, -10640, -5135, 28648], [0, 0, -10964, 30878], [0, 0, -1983, 32707], [287, 190, 424, 32762], [0, 0, -7126, 31983], [0, 0, -3837, 32542], [5, 12, -704, 32759], [0, 0, -7298, 31944], [0, 0, -3967, 32526], [-79, -143, 45, 32767], [0, 0, -6689, 32077], [0, 0, -3753, 32551], [-138, -212, 375, 32764], [0, 0, -6482, 32119], [0, 0, -3702, 32557]] },
    // 403 pack
    HandFit { centre: [-0.0541306, -0.0004000, -0.0800000], offset: [0.0255341, 0.0333915, -0.0015863], axes: [2, 1, 3], mirror: 1,
        joints: [[-6787, 937, -5116, 31632], [0, 0, -4, 32767], [0, 0, -15130, 29065], [554, 184, 1391, 32732], [0, 0, -7470, 31904], [0, 0, -3993, 32523], [-13, -30, 605, 32761], [0, 0, -7022, 32006], [0, 0, -3832, 32542], [-40, -60, 686, 32760], [0, 0, -6591, 32097], [0, 0, -3701, 32557], [-25, -40, -513, 32763], [0, 0, -7057, 31998], [0, 0, -3927, 32531]] },
    // 404 tray
    HandFit { centre: [-0.0006500, -0.0008000, -0.0215000], offset: [0.0286119, 0.0231762, -0.0106643], axes: [2, -3, 1], mirror: 1,
        joints: [[2744, -2759, 5615, 32047], [0, 0, -1960, 32708], [0, 0, -1452, 32735], [29, -610, -2066, 32696], [0, 0, -5262, 32342], [0, 0, -2573, 32666], [22, 49, -2608, 32663], [0, 0, -5571, 32290], [0, 0, -2716, 32654], [0, 338, -2293, 32685], [0, 0, -5472, 32307], [0, 0, -2707, 32655], [-37, 936, -2236, 32677], [0, 0, -5494, 32303], [0, 0, -2750, 32651]] },
    // 405 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1065050], offset: [0.0691465, 0.0376597, -0.0021388], axes: [1, -2, 3], mirror: 1,
        joints: [[-4043, -14433, -3762, 28894], [0, 0, -8346, 31686], [0, 0, -5552, 32293], [65, -112, -7032, 32003], [0, 0, -11641, 30630], [0, 0, -5644, 32277], [66, 112, -7629, 31866], [0, 0, -12160, 30427], [0, 0, -5985, 32216], [-54, -45, -6263, 32163], [0, 0, -11399, 30720], [0, 0, -5691, 32269], [-223, -193, -5506, 32300], [0, 0, -11001, 30865], [0, 0, -5549, 32294]] },
    // 406 wrap
    HandFit { centre: [-0.0001000, 0.0008500, 0.1307300], offset: [0.0680650, 0.0369899, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3394, -14371, -4191, 28949], [0, 0, -7413, 31918], [0, 0, -5489, 32304], [-42, -65, -7530, 31890], [0, 0, -11967, 30504], [0, 0, -5848, 32241], [71, 120, -8099, 31750], [0, 0, -12465, 30303], [0, 0, -6166, 32182], [-38, -31, -6676, 32080], [0, 0, -11672, 30618], [0, 0, -5830, 32244], [-204, -170, -5880, 32234], [0, 0, -11231, 30782], [0, 0, -5655, 32275]] },
    // 407 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1287750], offset: [0.0647557, 0.0484087, 0.0000005], axes: [1, -2, 3], mirror: 1,
        joints: [[-2061, -12238, -2632, 30212], [0, 0, -10861, 30915], [0, 0, -5818, 32246], [47, 57, -4799, 32414], [0, 0, -10904, 30900], [0, 0, -5619, 32282], [99, 188, -6028, 32207], [0, 0, -11994, 30493], [0, 0, -6034, 32207], [-284, -300, -3559, 32571], [0, 0, -10732, 30960], [0, 0, -5652, 32276], [-362, -385, -2661, 32655], [0, 0, -10451, 31056], [0, 0, -5518, 32299]] },
    // 408 wrap
    HandFit { centre: [0.0001000, 0.0000000, 0.1308425], offset: [0.0670042, 0.0378423, -0.0000016], axes: [1, -2, 3], mirror: 1,
        joints: [[-3116, -14135, -4379, 29069], [0, 0, -7307, 31942], [0, 0, -5213, 32350], [-21, -32, -7283, 31947], [0, 0, -11924, 30520], [0, 0, -5848, 32241], [115, 90, -7976, 31781], [0, 0, -12335, 30356], [0, 0, -6053, 32203], [-72, -61, -6436, 32129], [0, 0, -11449, 30702], [0, 0, -5711, 32265], [-184, -156, -5781, 32252], [0, 0, -11093, 30832], [0, 0, -5582, 32288]] },
    // 409 wrap
    HandFit { centre: [0.0000500, -0.0000500, 0.1309000], offset: [0.0681276, 0.0362928, -0.0057677], axes: [1, -2, 3], mirror: 1,
        joints: [[-3811, -14469, -4089, 28863], [0, 0, -7768, 31833], [0, 0, -5307, 32334], [-23, -29, -7452, 31908], [0, 0, -12031, 30479], [0, 0, -5926, 32227], [75, 132, -8081, 31755], [0, 0, -12471, 30301], [0, 0, -6181, 32179], [-63, -52, -6566, 32102], [0, 0, -11594, 30647], [0, 0, -5796, 32250], [-179, -150, -5893, 32232], [0, 0, -11222, 30786], [0, 0, -5650, 32276]] },
    // 410 wrap
    HandFit { centre: [0.0000500, -0.0005500, 0.0835975], offset: [0.0624106, 0.0369357, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3840, -13103, -3760, 29548], [0, 0, -9652, 31313], [0, 0, -5068, 32373], [44, 28, -7608, 31872], [0, 0, -12793, 30166], [0, 0, -6328, 32150], [69, 104, -8240, 31714], [0, 0, -13158, 30009], [0, 0, -6556, 32104], [-78, -60, -6796, 32054], [0, 0, -12278, 30380], [0, 0, -6203, 32174], [-337, -264, -5906, 32227], [0, 0, -11752, 30587], [0, 0, -5987, 32215]] },
    // 411 wrap
    HandFit { centre: [0.0000500, -0.0007000, 0.0830875], offset: [0.0625958, 0.0365993, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3942, -13187, -3603, 29517], [0, 0, -9941, 31223], [0, 0, -5085, 32370], [28, 21, -7676, 31855], [0, 0, -12859, 30138], [0, 0, -6373, 32141], [73, 104, -8319, 31693], [0, 0, -13202, 29990], [0, 0, -6564, 32103], [-76, -58, -6881, 32036], [0, 0, -12335, 30357], [0, 0, -6226, 32170], [-326, -253, -6011, 32208], [0, 0, -11822, 30560], [0, 0, -6020, 32209]] },
    // 412 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0559725], offset: [0.0608190, 0.0371850, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3813, -12952, -2780, 29726], [0, 0, -11161, 30808], [0, 0, -5892, 32233], [43, 41, -7275, 31949], [0, 0, -12860, 30138], [0, 0, -6385, 32139], [100, 73, -7995, 31776], [0, 0, -13181, 29999], [0, 0, -6558, 32104], [-85, -67, -6508, 32114], [0, 0, -12258, 30388], [0, 0, -6200, 32175], [-436, -333, -5446, 32307], [0, 0, -11684, 30613], [0, 0, -5990, 32215]] },
    // 413 wrap
    HandFit { centre: [0.0000000, -0.0006000, 0.0559725], offset: [0.0624024, 0.0368683, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3857, -13125, -3681, 29546], [0, 0, -9745, 31284], [0, 0, -5153, 32359], [16, 10, -7595, 31875], [0, 0, -12829, 30151], [0, 0, -6394, 32137], [73, 100, -8250, 31711], [0, 0, -13177, 30001], [0, 0, -6574, 32101], [-79, -61, -6808, 32052], [0, 0, -12300, 30371], [0, 0, -6218, 32172], [-336, -263, -5926, 32224], [0, 0, -11779, 30577], [0, 0, -6002, 32213]] },
    // 414 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0922275], offset: [0.0682444, 0.0347075, -0.0123486], axes: [1, -2, 3], mirror: 1,
        joints: [[-3337, -15392, -1654, 28686], [0, 0, -10465, 31051], [0, 0, -7593, 31875], [56, 61, -7647, 31862], [0, 0, -11851, 30549], [0, 0, -5762, 32256], [478, 527, -7081, 31985], [0, 0, -11462, 30697], [0, 0, -5547, 32294], [-396, -516, -3627, 32559], [0, 0, -9387, 31394], [0, 0, -4781, 32416], [-1261, -1786, -759, 32685], [0, 0, -7794, 31826], [0, 0, -4122, 32507]] },
    // 415 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0042000], offset: [0.0323824, 0.0334168, -0.0063401], axes: [2, -3, 1], mirror: 1,
        joints: [[1275, -1517, 6907, 31969], [0, 0, -2739, 32652], [0, 0, -1558, 32730], [165, -390, -3897, 32532], [0, 0, -6436, 32129], [0, 0, -3053, 32624], [105, 162, -3917, 32532], [0, 0, -6468, 32122], [0, 0, -3073, 32623], [2, 302, -3080, 32621], [0, 0, -6074, 32199], [0, 0, -2950, 32634], [-62, 901, -2682, 32645], [0, 0, -5908, 32230], [0, 0, -2926, 32636]] },
    // 416 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0040000], offset: [0.0282354, 0.0220000, -0.0060000], axes: [2, -3, 1], mirror: 1,
        joints: [[822, 513, 8550, 31617], [0, 0, -232, 32766], [0, 0, -1215, 32744], [18, -601, -1222, 32739], [0, 0, -4721, 32425], [0, 0, -2342, 32683], [4, 19, -1653, 32725], [0, 0, -4965, 32389], [0, 0, -2459, 32675], [-4, 324, -1657, 32723], [0, 0, -5018, 32380], [0, 0, -2506, 32671], [-11, 970, -1721, 32707], [0, 0, -5096, 32368], [0, 0, -2569, 32666]] },
    // 417 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0040000], offset: [0.0282354, 0.0220000, -0.0060000], axes: [2, -3, 1], mirror: 1,
        joints: [[822, 513, 8550, 31617], [0, 0, -232, 32766], [0, 0, -1215, 32744], [18, -601, -1222, 32739], [0, 0, -4721, 32425], [0, 0, -2342, 32683], [4, 19, -1653, 32725], [0, 0, -4965, 32389], [0, 0, -2459, 32675], [-4, 324, -1657, 32723], [0, 0, -5018, 32380], [0, 0, -2506, 32671], [-11, 970, -1721, 32707], [0, 0, -5096, 32368], [0, 0, -2569, 32666]] },
    // 418 tray
    HandFit { centre: [0.0000000, 0.0000000, -0.0174000], offset: [0.0201082, 0.0430811, -0.0186492], axes: [2, -3, 1], mirror: 1,
        joints: [[-1807, -7927, 8878, 30476], [0, 0, -3, 32767], [0, 0, -454, 32764], [35, -649, -3734, 32547], [0, 0, -6161, 32183], [0, 0, -2931, 32636], [89, 124, -4381, 32472], [0, 0, -6487, 32118], [0, 0, -3033, 32626], [28, 401, -3274, 32601], [0, 0, -6018, 32210], [0, 0, -2918, 32637], [-27, 931, -2353, 32669], [0, 0, -5590, 32287], [0, 0, -2779, 32649]] },
    // 419 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0060000], offset: [0.0223623, 0.0363356, -0.0135146], axes: [2, -3, 1], mirror: 1,
        joints: [[2923, -5367, 4650, 31854], [0, 0, -2295, 32687], [0, 0, -1449, 32735], [292, -296, -5429, 32311], [0, 0, -7215, 31963], [0, 0, -3397, 32590], [126, 269, -5010, 32380], [0, 0, -6873, 32038], [0, 0, -3168, 32614], [25, 346, -3547, 32573], [0, 0, -6129, 32189], [0, 0, -2919, 32637], [-63, 890, -2781, 32637], [0, 0, -5740, 32260], [0, 0, -2791, 32648]] },
    // 420 pack
    HandFit { centre: [-0.0554668, 0.0002500, -0.1067500], offset: [0.0275315, 0.0330000, -0.0011084], axes: [2, 1, 3], mirror: 1,
        joints: [[11238, -12236, -4446, 27891], [0, 0, -13583, 29819], [0, 0, -14733, 29268], [508, 223, 1142, 32742], [0, 0, -6682, 32078], [0, 0, -3634, 32565], [-43, -96, 713, 32759], [0, 0, -6461, 32124], [0, 0, -3586, 32570], [-66, -121, 919, 32754], [0, 0, -6163, 32182], [0, 0, -3512, 32578], [-69, -120, 48, 32767], [0, 0, -6543, 32107], [0, 0, -3700, 32557]] },
    // 421 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0060000], offset: [0.0289554, 0.0350833, -0.0001115], axes: [2, -3, 1], mirror: 1,
        joints: [[141, 569, 7962, 31779], [0, 0, -3091, 32621], [0, 0, -1654, 32725], [54, -651, -3421, 32581], [0, 0, -6113, 32192], [0, 0, -2831, 32644], [85, 263, -4144, 32503], [0, 0, -6636, 32088], [0, 0, -3002, 32629], [17, 375, -2867, 32639], [0, 0, -5964, 32220], [0, 0, -2864, 32642], [-46, 907, -2322, 32672], [0, 0, -5676, 32272], [0, 0, -2809, 32646]] },
    // 422 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0060000], offset: [0.0328429, 0.0238819, -0.0064345], axes: [2, -3, 1], mirror: 1,
        joints: [[3070, -3002, 4924, 32109], [0, 0, -2586, 32665], [0, 0, -1589, 32728], [221, -218, -2702, 32654], [0, 0, -5705, 32266], [0, 0, -2784, 32648], [29, 63, -2342, 32683], [0, 0, -5531, 32297], [0, 0, -2718, 32654], [-11, 279, -2241, 32689], [0, 0, -5516, 32299], [0, 0, -2734, 32653], [-29, 933, -2466, 32661], [0, 0, -5681, 32271], [0, 0, -2839, 32644]] },
    // 423 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0423300], offset: [0.0656097, 0.0403461, 0.0010634], axes: [1, -2, 3], mirror: 1,
        joints: [[-3713, -13914, -2992, 29281], [0, 0, -10315, 31101], [0, 0, -5253, 32343], [40, 30, -6470, 32122], [0, 0, -11547, 30665], [0, 0, -5670, 32273], [97, 78, -7234, 31958], [0, 0, -11861, 30545], [0, 0, -5828, 32245], [-59, -50, -5792, 32251], [0, 0, -10996, 30867], [0, 0, -5499, 32302], [-306, -296, -4793, 32412], [0, 0, -10408, 31070], [0, 0, -5262, 32342]] },
    // 424 pack
    HandFit { centre: [-0.0404413, 0.0012500, -0.1089000], offset: [0.0335604, 0.0330000, 0.0000416], axes: [2, 1, 3], mirror: 1,
        joints: [[11595, -11791, -5050, 27834], [0, 0, -10871, 30911], [0, 0, -12673, 30217], [392, 261, 126, 32763], [0, 0, -7632, 31866], [0, 0, -4005, 32521], [5, -4, -1095, 32749], [0, 0, -7557, 31884], [0, 0, -4004, 32521], [-77, -126, -463, 32763], [0, 0, -6985, 32014], [0, 0, -3858, 32539], [-187, -270, -220, 32765], [0, 0, -6743, 32066], [0, 0, -3779, 32548]] },
    // 425 bar
    HandFit { centre: [0.0000000, 0.0000000, 0.0250500], offset: [0.0484045, 0.0375839, -0.0165012], axes: [3, 2, 1], mirror: 1,
        joints: [[-3303, -11059, -1003, 30651], [0, 0, -13574, 29823], [0, 0, -9286, 31424], [180, 116, -6415, 32132], [0, 0, -13648, 29789], [0, 0, -7133, 31981], [20, 13, -7325, 31938], [0, 0, -14020, 29616], [0, 0, -7304, 31943], [-317, -238, -5668, 32271], [0, 0, -12953, 30098], [0, 0, -6873, 32038], [-946, -758, -4402, 32447], [0, 0, -12258, 30388], [0, 0, -6564, 32103]] },
    // 426 tray
    HandFit { centre: [0.0000000, -0.0007500, -0.0189000], offset: [0.0290190, 0.0316134, -0.0137896], axes: [2, -3, 1], mirror: 1,
        joints: [[2173, -3094, 6773, 31836], [0, 0, -2164, 32695], [0, 0, -1463, 32734], [43, -637, -3751, 32545], [0, 0, -6463, 32123], [0, 0, -3108, 32619], [80, 115, -4296, 32484], [0, 0, -6733, 32068], [0, 0, -3199, 32611], [8, 361, -3260, 32602], [0, 0, -6184, 32178], [0, 0, -3006, 32629], [-29, 955, -2727, 32639], [0, 0, -5925, 32227], [0, 0, -2936, 32635]] },
    // 427 tray
    HandFit { centre: [-0.0004500, -0.0015500, -0.0573000], offset: [0.0322925, 0.0403797, -0.0077806], axes: [2, -3, 1], mirror: 1,
        joints: [[2974, -2436, 3723, 32327], [0, 0, -2808, 32646], [0, 0, -1526, 32731], [56, -723, -5753, 32250], [0, 0, -7156, 31976], [0, 0, -3200, 32610], [108, 272, -6410, 32133], [0, 0, -7462, 31906], [0, 0, -3246, 32606], [38, 413, -4458, 32460], [0, 0, -6528, 32110], [0, 0, -3021, 32627], [-113, 809, -3313, 32589], [0, 0, -6025, 32208], [0, 0, -2930, 32636]] },
    // 428 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1045925], offset: [0.0584804, 0.0341429, -0.0022276], axes: [1, -2, 3], mirror: 1,
        joints: [[-3634, -12413, -3659, 29883], [0, 0, -9820, 31261], [0, 0, -5812, 32247], [-6, 4, -8234, 31716], [0, 0, -13801, 29719], [0, 0, -6975, 32016], [85, 58, -8782, 31568], [0, 0, -14017, 29617], [0, 0, -7057, 31998], [-89, -60, -7446, 31910], [0, 0, -13236, 29975], [0, 0, -6738, 32067], [-410, -295, -6552, 32101], [0, 0, -12801, 30163], [0, 0, -6583, 32099]] },
    // 429 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1314375], offset: [0.0669329, 0.0377794, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3134, -14121, -4372, 29075], [0, 0, -7332, 31936], [0, 0, -5222, 32348], [-21, -32, -7299, 31944], [0, 0, -11936, 30516], [0, 0, -5854, 32240], [115, 90, -7990, 31778], [0, 0, -12345, 30352], [0, 0, -6057, 32202], [-72, -60, -6451, 32126], [0, 0, -11461, 30697], [0, 0, -5717, 32264], [-184, -154, -5795, 32250], [0, 0, -11105, 30828], [0, 0, -5588, 32287]] },
    // 430 wrap
    HandFit { centre: [-0.0000500, -0.0004500, 0.1307725], offset: [0.0710277, 0.0366820, -0.0000823], axes: [1, -2, 3], mirror: 1,
        joints: [[-3923, -15086, -3754, 28576], [0, 0, -7923, 31795], [0, 0, -5315, 32333], [-33, -28, -7157, 31976], [0, 0, -11893, 30532], [0, 0, -5837, 32243], [110, 87, -7855, 31811], [0, 0, -12331, 30358], [0, 0, -6058, 32202], [-59, -48, -6384, 32139], [0, 0, -11524, 30674], [0, 0, -5766, 32256], [-143, -119, -5908, 32230], [0, 0, -11248, 30776], [0, 0, -5662, 32274]] },
    // 431 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1307725], offset: [0.0667205, 0.0376592, -0.0000045], axes: [1, -2, 3], mirror: 1,
        joints: [[-4138, -14146, -2787, 29132], [0, 0, -10543, 31025], [0, 0, -5466, 32308], [19, 25, -6998, 32011], [0, 0, -12004, 30489], [0, 0, -5883, 32234], [101, 81, -7706, 31848], [0, 0, -12287, 30376], [0, 0, -6028, 32208], [-40, -34, -6318, 32152], [0, 0, -11483, 30689], [0, 0, -5727, 32263], [-253, -217, -5413, 32315], [0, 0, -10991, 30869], [0, 0, -5541, 32295]] },
    // 432 wrap
    HandFit { centre: [-0.0007000, -0.0006000, 0.0558000], offset: [0.0594215, 0.0387331, -0.0000001], axes: [1, -2, 3], mirror: 1,
        joints: [[-3266, -12970, -2787, 29783], [0, 0, -10885, 30906], [0, 0, -6344, 32147], [38, 27, -7153, 31977], [0, 0, -12668, 30219], [0, 0, -6310, 32154], [95, 70, -7884, 31804], [0, 0, -13030, 30065], [0, 0, -6501, 32116], [-93, -74, -6379, 32140], [0, 0, -12079, 30459], [0, 0, -6119, 32191], [-449, -363, -5297, 32331], [0, 0, -11419, 30713], [0, 0, -5836, 32243]] },
    // 433 wrap
    HandFit { centre: [0.0000000, -0.0006000, 0.0559725], offset: [0.0623451, 0.0368204, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3851, -13157, -3647, 29537], [0, 0, -9953, 31219], [0, 0, -5023, 32380], [39, 25, -7622, 31868], [0, 0, -12822, 30154], [0, 0, -6344, 32147], [72, 105, -8258, 31709], [0, 0, -13178, 30000], [0, 0, -6566, 32102], [-78, -60, -6813, 32051], [0, 0, -12299, 30371], [0, 0, -6214, 32172], [-337, -264, -5927, 32224], [0, 0, -11775, 30578], [0, 0, -6000, 32213]] },
    // 434 wrap
    HandFit { centre: [0.0000500, -0.0005500, 0.0559725], offset: [0.0624110, 0.0369345, 0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-3842, -13102, -3760, 29548], [0, 0, -9652, 31313], [0, 0, -5070, 32372], [44, 28, -7608, 31871], [0, 0, -12794, 30166], [0, 0, -6328, 32150], [69, 104, -8240, 31714], [0, 0, -13158, 30009], [0, 0, -6556, 32104], [-78, -60, -6796, 32054], [0, 0, -12278, 30380], [0, 0, -6203, 32174], [-337, -264, -5907, 32227], [0, 0, -11752, 30587], [0, 0, -5987, 32215]] },
    // 435 tray
    HandFit { centre: [0.0000000, -0.0004000, 0.0036000], offset: [0.0303997, 0.0249408, -0.0001228], axes: [2, -3, 1], mirror: 1,
        joints: [[367, 620, 8032, 31759], [0, 0, -2587, 32665], [0, 0, -1580, 32729], [117, -534, -3498, 32575], [0, 0, -6180, 32179], [0, 0, -2987, 32631], [20, 44, -3280, 32602], [0, 0, -6087, 32197], [0, 0, -2961, 32633], [11, 364, -2747, 32650], [0, 0, -5844, 32242], [0, 0, -2878, 32640], [-17, 960, -2357, 32668], [0, 0, -5665, 32274], [0, 0, -2829, 32645]] },
    // 436 tray
    HandFit { centre: [0.0000000, 0.0000000, -0.0172000], offset: [0.0279687, 0.0309571, -0.0123741], axes: [2, -3, 1], mirror: 1,
        joints: [[1361, -3178, 7299, 31756], [0, 0, -2039, 32704], [0, 0, -1466, 32734], [45, -621, -3201, 32604], [0, 0, -6036, 32206], [0, 0, -2900, 32638], [72, 107, -3759, 32550], [0, 0, -6339, 32148], [0, 0, -3010, 32628], [-3, 333, -2807, 32645], [0, 0, -5892, 32233], [0, 0, -2887, 32640], [-45, 923, -2474, 32660], [0, 0, -5739, 32260], [0, 0, -2856, 32642]] },
    // 437 pack
    HandFit { centre: [-0.0567967, -0.0000500, -0.1162000], offset: [0.0285748, 0.0352656, -0.0007652], axes: [2, 1, 3], mirror: 1,
        joints: [[10242, -9475, -4297, 29335], [0, 0, -12987, 30083], [0, 0, -3103, 32620], [160, 72, 987, 32752], [0, 0, -5955, 32221], [0, 0, -3313, 32599], [-8, -25, 531, 32763], [0, 0, -6058, 32202], [0, 0, -3401, 32590], [-56, -112, 765, 32758], [0, 0, -5916, 32228], [0, 0, -3394, 32591], [-82, -133, -23, 32767], [0, 0, -6320, 32152], [0, 0, -3586, 32570]] },
    // 438 pack
    HandFit { centre: [-0.0595365, -0.0000500, -0.0752500], offset: [0.0295110, 0.0330067, -0.0219996], axes: [2, 1, 3], mirror: 1,
        joints: [[12800, -5080, -165, 29732], [0, 0, -9584, 31334], [0, 0, -12766, 30178], [11, 22, 74, 32767], [0, 0, -6181, 32179], [0, 0, -3455, 32584], [-6, -17, -311, 32766], [0, 0, -6382, 32139], [0, 0, -3559, 32573], [-56, -132, -67, 32767], [0, 0, -6322, 32151], [0, 0, -3588, 32570], [-60, -75, -1006, 32751], [0, 0, -6873, 32038], [0, 0, -3863, 32538]] },
    // 439 pack
    HandFit { centre: [-0.0595366, -0.0000500, -0.0752500], offset: [0.0293927, 0.0330003, -0.0219996], axes: [2, 1, 3], mirror: 1,
        joints: [[12766, -5002, -127, 29760], [0, 0, -9530, 31351], [0, 0, -12957, 30096], [11, 23, 90, 32767], [0, 0, -6168, 32181], [0, 0, -3455, 32584], [-7, -18, -300, 32766], [0, 0, -6366, 32143], [0, 0, -3551, 32574], [-40, -131, -58, 32767], [0, 0, -6298, 32156], [0, 0, -3571, 32572], [-59, -75, -989, 32752], [0, 0, -6845, 32044], [0, 0, -3847, 32540]] },
    // 440 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0967700], offset: [0.0827013, 0.0471327, -0.0000001], axes: [1, -2, 3], mirror: 1,
        joints: [[-2392, -13208, -3168, 29723], [0, 0, -9535, 31349], [0, 0, -5455, 32310], [4, -12, -5412, 32317], [0, 0, -10284, 31111], [0, 0, -5091, 32369], [99, 87, -6355, 32145], [0, 0, -10918, 30895], [0, 0, -5374, 32323], [-89, -94, -4619, 32440], [0, 0, -9940, 31223], [0, 0, -5013, 32381], [-457, -456, -3284, 32596], [0, 0, -9144, 31465], [0, 0, -4661, 32434]] },
    // 441 wrap
    HandFit { centre: [0.0000500, 0.0000000, 0.1301775], offset: [0.0649237, 0.0471060, -0.0000000], axes: [1, -2, 3], mirror: 1,
        joints: [[-1861, -12626, -2914, 30038], [0, 0, -10351, 31089], [0, 0, -5604, 32284], [84, 60, -5276, 32339], [0, 0, -11187, 30798], [0, 0, -5701, 32267], [94, 141, -6455, 32125], [0, 0, -11960, 30506], [0, 0, -5991, 32215], [-223, -229, -4259, 32488], [0, 0, -10723, 30963], [0, 0, -5634, 32279], [-525, -579, -3096, 32611], [0, 0, -9994, 31206], [0, 0, -5317, 32333]] },
    // 442 wrap
    HandFit { centre: [0.0005000, 0.0013000, 0.1118425], offset: [0.0793867, 0.0407109, -0.0152157], axes: [1, -2, 3], mirror: 1,
        joints: [[-3131, -13133, -3477, 29653], [0, 0, -9033, 31497], [0, 0, -5896, 32232], [-43, -19, -6034, 32207], [0, 0, -12734, 30191], [0, 0, -6251, 32165], [-15, -204, -6591, 32097], [0, 0, -13720, 29756], [0, 0, -6755, 32063], [-7, -33, -3550, 32574], [0, 0, -12215, 30405], [0, 0, -6135, 32188], [-280, -259, -1731, 32719], [0, 0, -10635, 30993], [0, 0, -5429, 32314]] },
    // 443 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0060000], offset: [0.0223623, 0.0363356, -0.0135146], axes: [2, -3, 1], mirror: 1,
        joints: [[2923, -5367, 4650, 31854], [0, 0, -2295, 32687], [0, 0, -1449, 32735], [292, -296, -5429, 32311], [0, 0, -7215, 31963], [0, 0, -3397, 32590], [126, 269, -5010, 32380], [0, 0, -6873, 32038], [0, 0, -3168, 32614], [25, 346, -3547, 32573], [0, 0, -6129, 32189], [0, 0, -2919, 32637], [-63, 890, -2781, 32637], [0, 0, -5740, 32260], [0, 0, -2791, 32648]] },
    // 444 tray
    HandFit { centre: [0.0000000, 0.0000000, -0.0010000], offset: [0.0284797, 0.0483228, -0.0061512], axes: [2, -3, 1], mirror: 1,
        joints: [[-7456, -8331, 9042, 29443], [0, 0, -4, 32767], [0, 0, -1147, 32747], [27, -617, -2296, 32681], [0, 0, -5357, 32326], [0, 0, -2592, 32664], [61, 96, -3050, 32624], [0, 0, -5725, 32263], [0, 0, -2714, 32654], [-5, 324, -2174, 32693], [0, 0, -5321, 32332], [0, 0, -2615, 32663], [-14, 952, -1841, 32701], [0, 0, -5186, 32354], [0, 0, -2597, 32664]] },
    // 445 tray
    HandFit { centre: [-0.0002500, 0.0000000, 0.0049000], offset: [0.0344203, 0.0490000, -0.0064034], axes: [2, -3, 1], mirror: 1,
        joints: [[-7282, -8981, 8937, 29328], [0, 0, 0, 32767], [0, 0, -1691, 32723], [29, -610, -2271, 32682], [0, 0, -5428, 32314], [0, 0, -2637, 32661], [54, 88, -3022, 32627], [0, 0, -5876, 32236], [0, 0, -2839, 32644], [3, 321, -2437, 32675], [0, 0, -5586, 32287], [0, 0, -2755, 32651], [-9, 992, -2406, 32664], [0, 0, -5584, 32288], [0, 0, -2782, 32649]] },
    // 446 tray
    HandFit { centre: [-0.0000015, -0.0000019, 0.0039998], offset: [0.0282354, 0.0220000, -0.0060000], axes: [2, -3, 1], mirror: 1,
        joints: [[822, 513, 8550, 31617], [0, 0, -232, 32766], [0, 0, -1215, 32744], [18, -601, -1222, 32739], [0, 0, -4721, 32425], [0, 0, -2342, 32683], [4, 19, -1653, 32725], [0, 0, -4965, 32389], [0, 0, -2459, 32675], [-4, 324, -1657, 32723], [0, 0, -5018, 32380], [0, 0, -2506, 32671], [-11, 970, -1721, 32707], [0, 0, -5096, 32368], [0, 0, -2569, 32666]] },
    // 447 pack
    HandFit { centre: [-0.0595369, -0.0000500, -0.0752500], offset: [0.0295986, 0.0330034, -0.0219998], axes: [2, 1, 3], mirror: 1,
        joints: [[12760, -5148, -381, 29736], [0, 0, -9474, 31368], [0, 0, -12621, 30239], [-9, 18, 67, 32767], [0, 0, -6203, 32175], [0, 0, -3463, 32583], [124, -14, -294, 32765], [0, 0, -6426, 32131], [0, 0, -3616, 32567], [143, -141, -45, 32766], [0, 0, -6379, 32140], [0, 0, -3645, 32564], [-60, -76, -999, 32752], [0, 0, -6929, 32026], [0, 0, -3900, 32534]] },
    // 448 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0069000], offset: [0.0216832, 0.0377398, -0.0117181], axes: [2, -3, 1], mirror: 1,
        joints: [[2378, -5903, 4621, 31809], [0, 0, -2190, 32694], [0, 0, -1438, 32735], [281, -308, -5240, 32343], [0, 0, -7262, 31952], [0, 0, -3432, 32587], [85, 108, -4873, 32402], [0, 0, -6995, 32012], [0, 0, -3262, 32604], [-19, 268, -3479, 32581], [0, 0, -6249, 32166], [0, 0, -2988, 32631], [-65, 884, -2703, 32643], [0, 0, -5837, 32243], [0, 0, -2852, 32643]] },
    // 449 tray
    HandFit { centre: [-0.0117000, 0.0049500, -0.0201000], offset: [0.0292652, 0.0236603, -0.0111035], axes: [2, -3, 1], mirror: 1,
        joints: [[2570, -2561, 5803, 32044], [0, 0, -2000, 32706], [0, 0, -1456, 32735], [45, -586, -2164, 32690], [0, 0, -5337, 32329], [0, 0, -2605, 32663], [50, 94, -2635, 32661], [0, 0, -5609, 32283], [0, 0, -2727, 32653], [-1, 333, -2214, 32690], [0, 0, -5433, 32313], [0, 0, -2689, 32656], [-20, 960, -2126, 32684], [0, 0, -5417, 32316], [0, 0, -2713, 32654]] },
    // 450 tray
    HandFit { centre: [-0.0002500, 0.0000000, 0.0049000], offset: [0.0344203, 0.0490000, -0.0064034], axes: [2, -3, 1], mirror: 1,
        joints: [[-7282, -8981, 8937, 29328], [0, 0, 0, 32767], [0, 0, -1691, 32723], [29, -610, -2271, 32682], [0, 0, -5428, 32314], [0, 0, -2637, 32661], [54, 88, -3022, 32627], [0, 0, -5876, 32236], [0, 0, -2839, 32644], [3, 321, -2437, 32675], [0, 0, -5586, 32287], [0, 0, -2755, 32651], [-9, 992, -2406, 32664], [0, 0, -5584, 32288], [0, 0, -2782, 32649]] },
    // 451 tray
    HandFit { centre: [0.0000000, -0.0008000, -0.0183000], offset: [0.0293993, 0.0300145, -0.0140624], axes: [2, -3, 1], mirror: 1,
        joints: [[2314, -2994, 6622, 31867], [0, 0, -2124, 32698], [0, 0, -1464, 32734], [46, -630, -3599, 32563], [0, 0, -6280, 32160], [0, 0, -3017, 32628], [87, 126, -4124, 32506], [0, 0, -6527, 32110], [0, 0, -3084, 32622], [8, 359, -3102, 32618], [0, 0, -6023, 32209], [0, 0, -2930, 32636], [-43, 927, -2590, 32651], [0, 0, -5785, 32252], [0, 0, -2871, 32641]] },
    // 452 tray
    HandFit { centre: [0.0000000, -0.0240000, 0.0058000], offset: [0.0333844, 0.0423026, -0.0211615], axes: [2, -3, 1], mirror: 1,
        joints: [[-4345, -4661, 9177, 30803], [0, 0, -46, 32767], [0, 0, -404, 32765], [24, -611, -1665, 32719], [0, 0, -4995, 32384], [0, 0, -2463, 32674], [6, 21, -2062, 32702], [0, 0, -5222, 32348], [0, 0, -2572, 32666], [15, 332, -2062, 32700], [0, 0, -5283, 32338], [0, 0, -2627, 32661], [-11, 987, -2117, 32684], [0, 0, -5353, 32327], [0, 0, -2684, 32657]] },
    // 453 tray
    HandFit { centre: [0.0011000, -0.0026000, 0.0080000], offset: [0.0301968, 0.0266417, -0.0026155], axes: [2, -3, 1], mirror: 1,
        joints: [[712, 963, 7748, 31815], [0, 0, -2101, 32700], [0, 0, -1509, 32732], [115, -493, -2795, 32644], [0, 0, -5478, 32306], [0, 0, -2598, 32664], [-23, 42, -3050, 32625], [0, 0, -5641, 32278], [0, 0, -2666, 32658], [1, 318, -2296, 32685], [0, 0, -5380, 32322], [0, 0, -2641, 32660], [-22, 947, -1993, 32693], [0, 0, -5282, 32338], [0, 0, -2645, 32660]] },
    // 454 tray
    HandFit { centre: [0.0000000, 0.0006000, 0.0049000], offset: [0.0302427, 0.0232661, -0.0004492], axes: [2, -3, 1], mirror: 1,
        joints: [[564, 713, 8056, 31748], [0, 0, -2207, 32693], [0, 0, -1612, 32727], [60, -589, -2549, 32662], [0, 0, -5553, 32293], [0, 0, -2717, 32654], [51, 110, -2488, 32672], [0, 0, -5530, 32297], [0, 0, -2714, 32654], [-4, 322, -1927, 32709], [0, 0, -5270, 32340], [0, 0, -2624, 32662], [-15, 960, -1829, 32702], [0, 0, -5240, 32345], [0, 0, -2635, 32661]] },
    // 455 tray
    HandFit { centre: [0.0000000, -0.0007500, -0.0189000], offset: [0.0290190, 0.0316134, -0.0137896], axes: [2, -3, 1], mirror: 1,
        joints: [[2173, -3094, 6773, 31836], [0, 0, -2164, 32695], [0, 0, -1463, 32734], [43, -637, -3751, 32545], [0, 0, -6463, 32123], [0, 0, -3108, 32619], [80, 115, -4296, 32484], [0, 0, -6733, 32068], [0, 0, -3199, 32611], [8, 361, -3260, 32602], [0, 0, -6184, 32178], [0, 0, -3006, 32629], [-29, 955, -2727, 32639], [0, 0, -5925, 32227], [0, 0, -2936, 32635]] },
    // 456 tray
    HandFit { centre: [0.0085500, 0.0010000, -0.0143000], offset: [0.0303283, 0.0270286, -0.0037646], axes: [2, -3, 1], mirror: 1,
        joints: [[531, 599, 8183, 31719], [0, 0, -2128, 32698], [0, 0, -1488, 32733], [30, -629, -2780, 32643], [0, 0, -5668, 32273], [0, 0, -2719, 32654], [68, 105, -3497, 32580], [0, 0, -6051, 32203], [0, 0, -2869, 32641], [5, 351, -2525, 32668], [0, 0, -5590, 32287], [0, 0, -2733, 32653], [-25, 941, -2098, 32686], [0, 0, -5394, 32320], [0, 0, -2692, 32656]] },
    // 457 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.1045925], offset: [0.0584804, 0.0341429, -0.0022276], axes: [1, -2, 3], mirror: 1,
        joints: [[-3634, -12413, -3659, 29883], [0, 0, -9820, 31261], [0, 0, -5812, 32247], [-6, 4, -8234, 31716], [0, 0, -13801, 29719], [0, 0, -6975, 32016], [85, 58, -8782, 31568], [0, 0, -14017, 29617], [0, 0, -7057, 31998], [-89, -60, -7446, 31910], [0, 0, -13236, 29975], [0, 0, -6738, 32067], [-410, -295, -6552, 32101], [0, 0, -12801, 30163], [0, 0, -6583, 32099]] },
    // 458 tray
    HandFit { centre: [0.0000000, 0.0000000, 0.0054000], offset: [0.0260068, 0.0401072, -0.0095118], axes: [2, -3, 1], mirror: 1,
        joints: [[3595, -4422, 3983, 32021], [0, 0, -3050, 32625], [0, 0, -1579, 32729], [308, -218, -5514, 32298], [0, 0, -6799, 32054], [0, 0, -3048, 32625], [98, 235, -4976, 32386], [0, 0, -6589, 32098], [0, 0, -2968, 32632], [5, 352, -3452, 32583], [0, 0, -5913, 32229], [0, 0, -2806, 32647], [-51, 884, -2783, 32637], [0, 0, -5628, 32280], [0, 0, -2749, 32652]] },
    // 611 wrap
    HandFit { centre: [0.0000000, 0.0001500, 0.0326100], offset: [0.0628207, 0.0318958, -0.0182524], axes: [1, -2, 3], mirror: 1,
        joints: [[-4549, -14175, -3321, 29000], [0, 0, -9211, 31446], [0, 0, -5971, 32218], [-8, 18, -8112, 31747], [0, 0, -13075, 30045], [0, 0, -6508, 32114], [122, 84, -8858, 31546], [0, 0, -13522, 29847], [0, 0, -6740, 32066], [51, 96, -7198, 31966], [0, 0, -12388, 30335], [0, 0, -6291, 32157], [-447, -349, -5872, 32232], [0, 0, -11723, 30598], [0, 0, -6003, 32212]] },
    // 612 wrap
    HandFit { centre: [0.0000000, 0.0001500, 0.0326100], offset: [0.0628207, 0.0318958, -0.0182524], axes: [1, -2, 3], mirror: 1,
        joints: [[-4549, -14175, -3321, 29000], [0, 0, -9211, 31446], [0, 0, -5971, 32218], [-8, 18, -8112, 31747], [0, 0, -13075, 30045], [0, 0, -6508, 32114], [122, 84, -8858, 31546], [0, 0, -13522, 29847], [0, 0, -6740, 32066], [51, 96, -7198, 31966], [0, 0, -12388, 30335], [0, 0, -6291, 32157], [-447, -349, -5872, 32232], [0, 0, -11723, 30598], [0, 0, -6003, 32212]] },
    // 613 wrap
    HandFit { centre: [0.0000000, 0.0001500, 0.0326100], offset: [0.0628207, 0.0318958, -0.0182524], axes: [1, -2, 3], mirror: 1,
        joints: [[-4549, -14175, -3321, 29000], [0, 0, -9211, 31446], [0, 0, -5971, 32218], [-8, 18, -8112, 31747], [0, 0, -13075, 30045], [0, 0, -6508, 32114], [122, 84, -8858, 31546], [0, 0, -13522, 29847], [0, 0, -6740, 32066], [51, 96, -7198, 31966], [0, 0, -12388, 30335], [0, 0, -6291, 32157], [-447, -349, -5872, 32232], [0, 0, -11723, 30598], [0, 0, -6003, 32212]] },
    // 614 wrap
    HandFit { centre: [0.0000000, 0.0001500, 0.0326100], offset: [0.0628207, 0.0318958, -0.0182524], axes: [1, -2, 3], mirror: 1,
        joints: [[-4549, -14175, -3321, 29000], [0, 0, -9211, 31446], [0, 0, -5971, 32218], [-8, 18, -8112, 31747], [0, 0, -13075, 30045], [0, 0, -6508, 32114], [122, 84, -8858, 31546], [0, 0, -13522, 29847], [0, 0, -6740, 32066], [51, 96, -7198, 31966], [0, 0, -12388, 30335], [0, 0, -6291, 32157], [-447, -349, -5872, 32232], [0, 0, -11723, 30598], [0, 0, -6003, 32212]] },
    // 615 wrap
    HandFit { centre: [0.0000000, 0.0001500, 0.0326100], offset: [0.0628207, 0.0318958, -0.0182524], axes: [1, -2, 3], mirror: 1,
        joints: [[-4549, -14175, -3321, 29000], [0, 0, -9211, 31446], [0, 0, -5971, 32218], [-8, 18, -8112, 31747], [0, 0, -13075, 30045], [0, 0, -6508, 32114], [122, 84, -8858, 31546], [0, 0, -13522, 29847], [0, 0, -6740, 32066], [51, 96, -7198, 31966], [0, 0, -12388, 30335], [0, 0, -6291, 32157], [-447, -349, -5872, 32232], [0, 0, -11723, 30598], [0, 0, -6003, 32212]] },
    // 616 wrap
    HandFit { centre: [0.0000000, 0.0001500, 0.0326100], offset: [0.0628207, 0.0318958, -0.0182524], axes: [1, -2, 3], mirror: 1,
        joints: [[-4549, -14175, -3321, 29000], [0, 0, -9211, 31446], [0, 0, -5971, 32218], [-8, 18, -8112, 31747], [0, 0, -13075, 30045], [0, 0, -6508, 32114], [122, 84, -8858, 31546], [0, 0, -13522, 29847], [0, 0, -6740, 32066], [51, 96, -7198, 31966], [0, 0, -12388, 30335], [0, 0, -6291, 32157], [-447, -349, -5872, 32232], [0, 0, -11723, 30598], [0, 0, -6003, 32212]] },
    // 617 wrap
    HandFit { centre: [0.0000000, 0.0001500, 0.0326100], offset: [0.0628207, 0.0318958, -0.0182524], axes: [1, -2, 3], mirror: 1,
        joints: [[-4549, -14175, -3321, 29000], [0, 0, -9211, 31446], [0, 0, -5971, 32218], [-8, 18, -8112, 31747], [0, 0, -13075, 30045], [0, 0, -6508, 32114], [122, 84, -8858, 31546], [0, 0, -13522, 29847], [0, 0, -6740, 32066], [51, 96, -7198, 31966], [0, 0, -12388, 30335], [0, 0, -6291, 32157], [-447, -349, -5872, 32232], [0, 0, -11723, 30598], [0, 0, -6003, 32212]] },
    // 618 bar
    HandFit { centre: [-0.0007500, 0.0007500, 0.0500000], offset: [0.0162374, 0.0326231, 0.0126918], axes: [1, -2, 3], mirror: 1,
        joints: [[12679, -7693, -8364, 27996], [0, 0, -13587, 29817], [0, 0, -14945, 29161], [-935, 12, -13444, 29867], [0, 0, 23665, -22664], [0, 0, -12738, 30190], [-939, -158, -14131, 29548], [0, 0, 24072, -22231], [0, 0, -13020, 30069], [-739, -345, -13218, 29972], [0, 0, 23464, -22872], [0, 0, -12782, 30171], [2111, 852, -13410, 29810], [0, 0, 24252, -22034], [0, 0, -13470, 29870]] },
    // 619 bar
    HandFit { centre: [-0.0007500, 0.0007500, 0.0500000], offset: [0.0162374, 0.0326231, 0.0126918], axes: [1, -2, 3], mirror: 1,
        joints: [[12679, -7693, -8364, 27996], [0, 0, -13587, 29817], [0, 0, -14945, 29161], [-935, 12, -13444, 29867], [0, 0, 23665, -22664], [0, 0, -12738, 30190], [-939, -158, -14131, 29548], [0, 0, 24072, -22231], [0, 0, -13020, 30069], [-739, -345, -13218, 29972], [0, 0, 23464, -22872], [0, 0, -12782, 30171], [2111, 852, -13410, 29810], [0, 0, 24252, -22034], [0, 0, -13470, 29870]] },
    // 620 bar
    HandFit { centre: [0.0000000, 0.0000000, 0.0500000], offset: [0.0169953, 0.0348226, 0.0145733], axes: [1, -2, 3], mirror: 1,
        joints: [[11976, -8664, -8667, 27930], [0, 0, -13585, 29818], [0, 0, -15130, 29065], [-103, 119, -12288, 30375], [0, 0, 23868, -22450], [0, 0, -12779, 30172], [206, -193, -13998, 29625], [0, 0, 24274, -22010], [0, 0, -12607, 30245], [300, 65, -13412, 29895], [0, 0, 23794, -22528], [0, 0, -12785, 30170], [545, 493, -11834, 30547], [0, 0, 23825, -22495], [0, 0, -13327, 29934]] },
    // 621 wrap
    HandFit { centre: [0.0000000, 0.0001500, 0.0517650], offset: [0.0613488, 0.0380536, 0.0016059], axes: [1, -2, 3], mirror: 1,
        joints: [[-2713, -12780, -4792, 29665], [0, 0, -7279, 31948], [0, 0, -5481, 32305], [54, 35, -7435, 31912], [0, 0, -12637, 30232], [0, 0, -6241, 32167], [-26, -14, -8499, 31646], [0, 0, -13332, 29932], [0, 0, -6620, 32091], [-24, -8, -7689, 31852], [0, 0, -12842, 30146], [0, 0, -6453, 32125], [43, 28, -7970, 31783], [0, 0, -12970, 30091], [0, 0, -6546, 32106]] },
    // 622 wrap
    HandFit { centre: [0.0000000, 0.0001500, 0.0517650], offset: [0.0613488, 0.0380536, 0.0016059], axes: [1, -2, 3], mirror: 1,
        joints: [[-2713, -12780, -4792, 29665], [0, 0, -7279, 31948], [0, 0, -5481, 32305], [54, 35, -7435, 31912], [0, 0, -12637, 30232], [0, 0, -6241, 32167], [-26, -14, -8499, 31646], [0, 0, -13332, 29932], [0, 0, -6620, 32091], [-24, -8, -7689, 31852], [0, 0, -12842, 30146], [0, 0, -6453, 32125], [43, 28, -7970, 31783], [0, 0, -12970, 30091], [0, 0, -6546, 32106]] },
    // 623 wrap
    HandFit { centre: [0.0000000, 0.0001500, 0.0517650], offset: [0.0613488, 0.0380536, 0.0016059], axes: [1, -2, 3], mirror: 1,
        joints: [[-2713, -12780, -4792, 29665], [0, 0, -7279, 31948], [0, 0, -5481, 32305], [54, 35, -7435, 31912], [0, 0, -12637, 30232], [0, 0, -6241, 32167], [-26, -14, -8499, 31646], [0, 0, -13332, 29932], [0, 0, -6620, 32091], [-24, -8, -7689, 31852], [0, 0, -12842, 30146], [0, 0, -6453, 32125], [43, 28, -7970, 31783], [0, 0, -12970, 30091], [0, 0, -6546, 32106]] },
    // 624 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0178075], offset: [0.0577492, 0.0303588, -0.0071949], axes: [1, -2, 3], mirror: 1,
        joints: [[-2576, -14266, -5446, 28877], [0, 0, -5501, 32302], [0, 0, -5182, 32355], [40, 37, -8336, 31689], [0, 0, -12979, 30087], [0, 0, -6379, 32140], [-131, -87, -8867, 31544], [0, 0, -13293, 29950], [0, 0, -6561, 32103], [-173, -128, -8780, 31568], [0, 0, -13064, 30050], [0, 0, -6485, 32119], [-95, -145, -11026, 30856], [0, 0, -14091, 29582], [0, 0, -6968, 32018]] },
    // x060_food_0_6 pinch
    HandFit { centre: [0.0005914, 0.0006659, 0.0053215], offset: [0.0501211, 0.0527741, 0.0281666], axes: [3, 2, 1], mirror: 1,
        joints: [[4986, -3700, -2215, 32097], [0, 0, -3306, 32600], [0, 0, -2662, 32659], [575, 323, -7455, 31901], [0, 0, -14288, 29488], [0, 0, -7375, 31926], [287, 87, -9634, 31317], [0, 0, -15136, 29061], [0, 0, -7906, 31799], [158, 104, -11926, 30519], [0, 0, -16038, 28574], [0, 0, -8368, 31680], [-162, -46, -12714, 30199], [0, 0, -16195, 28485], [0, 0, -8446, 31660]] },
    // x060_seal_0_1 pinch
    HandFit { centre: [-0.0283742, 0.0000000, 0.0065426], offset: [0.0537896, 0.0571561, 0.0154699], axes: [3, 2, 1], mirror: 1,
        joints: [[4671, -4613, -3511, 31910], [0, 0, -3847, 32540], [0, 0, -2934, 32635], [-367, -125, -6397, 32134], [0, 0, -13871, 29686], [0, 0, -6995, 32012], [-66, 87, -14901, 29183], [0, 0, -20214, 25789], [0, 0, -10022, 31197], [162, 57, -14017, 29617], [0, 0, -18142, 27286], [0, 0, -9352, 31404], [-164, -55, -13621, 29801], [0, 0, -17325, 27812], [0, 0, -9010, 31504]] },
    // x062_food_0_6 pinch
    HandFit { centre: [0.0001406, -0.0000525, -0.0875146], offset: [0.0446156, 0.0517036, 0.0272533], axes: [2, 1, 3], mirror: 0,
        joints: [[4499, -5268, -3263, 31860], [0, 0, -3610, 32568], [0, 0, -2807, 32647], [16, 12, -7555, 31884], [0, 0, -13451, 29879], [0, 0, -6924, 32027], [-144, -26, -8951, 31520], [0, 0, -13347, 29925], [0, 0, -7140, 31980], [465, 306, -11734, 30589], [0, 0, -15433, 28905], [0, 0, -8078, 31756], [299, 187, -12356, 30346], [0, 0, -16171, 28499], [0, 0, -8492, 31647]] },
    // x062_seal_0_1 pinch
    HandFit { centre: [-0.0477268, -0.0000000, 0.0067392], offset: [0.0496069, 0.0555290, 0.0318225], axes: [3, 2, 1], mirror: 1,
        joints: [[4795, -3986, -4061, 31911], [0, 0, -4116, 32507], [0, 0, -2773, 32649], [148, 106, -7550, 31885], [0, 0, -14610, 29329], [0, 0, -7471, 31904], [1084, 630, -13303, 29919], [0, 0, -18380, 27127], [0, 0, -9267, 31429], [647, 436, -12793, 30157], [0, 0, -16730, 28174], [0, 0, -8677, 31597], [68, 89, -12612, 30242], [0, 0, -16510, 28303], [0, 0, -8640, 31607]] },
    // x063_lid_0_3 pinch
    HandFit { centre: [-0.0009826, 0.0000123, 0.2979516], offset: [0.0468746, 0.0553258, 0.0228697], axes: [1, -2, 3], mirror: 1,
        joints: [[4493, -2901, -4035, 32075], [0, 0, -4343, 32478], [0, 0, -3339, 32596], [220, 140, -7967, 31783], [0, 0, -14819, 29225], [0, 0, -7547, 31886], [606, 198, -11569, 30650], [0, 0, -16152, 28510], [0, 0, -8347, 31686], [252, 167, -12315, 30363], [0, 0, -16400, 28367], [0, 0, -8561, 31629], [-188, -46, -12791, 30167], [0, 0, -16421, 28355], [0, 0, -8577, 31625]] },
    // x064_lid_0_7 pinch
    HandFit { centre: [0.0000233, 0.0004851, 0.2887262], offset: [0.0472695, 0.0528022, 0.0248811], axes: [3, 2, 1], mirror: 1,
        joints: [[5130, -3471, -3263, 32010], [0, 0, -3843, 32541], [0, 0, -2907, 32638], [38, 28, -7930, 31793], [0, 0, -14236, 29513], [0, 0, -7335, 31935], [672, 337, -11306, 30745], [0, 0, -15732, 28743], [0, 0, -8158, 31735], [451, 276, -12565, 30257], [0, 0, -16493, 28314], [0, 0, -8600, 31618], [-80, -6, -12853, 30141], [0, 0, -16550, 28280], [0, 0, -8704, 31590]] },
    // x065_lid_0_1 pinch
    HandFit { centre: [0.0000000, 0.0000000, 0.2492624], offset: [0.0462084, 0.0552104, 0.0226924], axes: [1, -2, 3], mirror: 1,
        joints: [[4995, -3520, -4315, 31902], [0, 0, -4386, 32472], [0, 0, -2986, 32631], [156, 129, -8310, 31695], [0, 0, -14265, 29499], [0, 0, -7281, 31948], [612, 284, -13938, 29647], [0, 0, -16861, 28096], [0, 0, -8538, 31635], [257, 155, -13210, 29985], [0, 0, -16758, 28158], [0, 0, -8718, 31586], [-313, -113, -13358, 29919], [0, 0, -16730, 28174], [0, 0, -8757, 31575]] },
    // x066_lid_0_3 pinch
    HandFit { centre: [0.0004494, 0.0000000, 0.2694551], offset: [0.0479295, 0.0545014, 0.0215888], axes: [-2, 3, 1], mirror: 0,
        joints: [[5090, -3139, -4519, 31898], [0, 0, -4477, 32460], [0, 0, -2946, 32634], [83, 3, -7936, 31791], [0, 0, -14494, 29387], [0, 0, -7391, 31922], [632, 318, -13210, 29978], [0, 0, -17086, 27960], [0, 0, -8722, 31585], [208, 150, -12655, 30223], [0, 0, -16583, 28261], [0, 0, -8646, 31606], [-273, -92, -12995, 30079], [0, 0, -16554, 28278], [0, 0, -8638, 31608]] },
    // x067_lid_0_3 pinch
    HandFit { centre: [0.0000000, 0.0000000, 0.3027586], offset: [0.0511910, 0.0546080, 0.0222895], axes: [1, -2, 3], mirror: 1,
        joints: [[4877, -3810, -4361, 31880], [0, 0, -4393, 32471], [0, 0, -3002, 32629], [89, 297, -8149, 31736], [0, 0, -15186, 29035], [0, 0, -7767, 31833], [597, 144, -13216, 29977], [0, 0, -17833, 27489], [0, 0, -8987, 31511], [151, 57, -12790, 30167], [0, 0, -17118, 27940], [0, 0, -8888, 31539], [-361, -136, -13258, 29962], [0, 0, -16838, 28110], [0, 0, -8761, 31574]] },
    // x068_lid_0_3 pinch
    HandFit { centre: [-0.0010201, 0.0000000, 0.2984937], offset: [0.0503634, 0.0554286, 0.0224660], axes: [1, -2, 3], mirror: 1,
        joints: [[4636, -3765, -4306, 31929], [0, 0, -4468, 32461], [0, 0, -3203, 32610], [249, 165, -8061, 31759], [0, 0, -14963, 29151], [0, 0, -7594, 31875], [474, 280, -12905, 30114], [0, 0, -18170, 27268], [0, 0, -9292, 31422], [284, 113, -13141, 30015], [0, 0, -17339, 27803], [0, 0, -9025, 31500], [-329, -112, -13300, 29944], [0, 0, -16899, 28073], [0, 0, -8809, 31561]] },
    // x070_lid_0_1 pinch
    HandFit { centre: [0.0000000, 0.0000000, 0.2098439], offset: [0.0473081, 0.0492644, 0.0271414], axes: [3, 2, 1], mirror: 1,
        joints: [[4920, -3592, -660, 32189], [0, 0, -2209, 32692], [0, 0, -2459, 32675], [153, 130, -5466, 32307], [0, 0, -12595, 30250], [0, 0, -6576, 32100], [328, 244, -8403, 31669], [0, 0, -13720, 29756], [0, 0, -7237, 31958], [563, 266, -11748, 30582], [0, 0, -15899, 28651], [0, 0, -8300, 31698], [267, 172, -12252, 30389], [0, 0, -16445, 28342], [0, 0, -8637, 31608]] },
    // x071_lid_0_1 pinch
    HandFit { centre: [0.0000000, -0.0000108, 0.0192664], offset: [0.0468284, 0.0527124, 0.0205792], axes: [-2, 3, 1], mirror: 0,
        joints: [[5089, -3066, -4816, 31862], [0, 0, -4813, 32412], [0, 0, -3167, 32614], [65, 19, -8233, 31716], [0, 0, -15189, 29034], [0, 0, -7668, 31857], [315, 61, -11045, 30848], [0, 0, -16204, 28480], [0, 0, -8276, 31705], [93, 62, -12390, 30334], [0, 0, -16567, 28270], [0, 0, -8617, 31614], [-291, -107, -13071, 30045], [0, 0, -16608, 28246], [0, 0, -8651, 31604]] },
    // x078_lid_0_1 pinch
    HandFit { centre: [0.0000000, -0.0001409, 0.2049647], offset: [0.0460188, 0.0510044, 0.0214799], axes: [3, 2, 1], mirror: 1,
        joints: [[4838, -3674, -3859, 31967], [0, 0, -4076, 32513], [0, 0, -2957, 32633], [4, 3, -8057, 31761], [0, 0, -14153, 29553], [0, 0, -7283, 31947], [48, 67, -9931, 31226], [0, 0, -14684, 29292], [0, 0, -7739, 31840], [59, 45, -12216, 30405], [0, 0, -16308, 28421], [0, 0, -8521, 31640], [-112, -35, -13164, 30006], [0, 0, -16973, 28029], [0, 0, -8878, 31541]] },
    // x079_lid_0_1 pinch
    HandFit { centre: [0.0000000, -0.0001409, 0.2049647], offset: [0.0460188, 0.0510044, 0.0214799], axes: [3, 2, 1], mirror: 1,
        joints: [[4838, -3674, -3859, 31967], [0, 0, -4076, 32513], [0, 0, -2957, 32633], [4, 3, -8057, 31761], [0, 0, -14153, 29553], [0, 0, -7283, 31947], [48, 67, -9931, 31226], [0, 0, -14684, 29292], [0, 0, -7739, 31840], [59, 45, -12216, 30405], [0, 0, -16308, 28421], [0, 0, -8521, 31640], [-112, -35, -13164, 30006], [0, 0, -16973, 28029], [0, 0, -8878, 31541]] },
    // x088_sushi_0_1536 pinch
    HandFit { centre: [0.0343005, -0.0225001, 0.0199398], offset: [0.0465049, 0.0503595, 0.0236434], axes: [3, 2, 1], mirror: 1,
        joints: [[5023, -3301, -3042, 32067], [0, 0, -3532, 32576], [0, 0, -2691, 32656], [54, 36, -7668, 31857], [0, 0, -13857, 29693], [0, 0, -7098, 31989], [205, 52, -9814, 31262], [0, 0, -14564, 29353], [0, 0, -7608, 31872], [112, 84, -12066, 30464], [0, 0, -16089, 28545], [0, 0, -8400, 31672], [-103, -23, -12930, 30108], [0, 0, -16684, 28201], [0, 0, -8726, 31584]] },
    // x088_sushi_0_24 pinch
    HandFit { centre: [-0.0450004, 0.0225001, 0.0199398], offset: [0.0465050, 0.0503399, 0.0239044], axes: [3, 2, 1], mirror: 1,
        joints: [[5024, -3311, -2986, 32071], [0, 0, -3542, 32575], [0, 0, -2713, 32654], [51, 33, -7691, 31852], [0, 0, -13839, 29701], [0, 0, -7108, 31987], [266, 64, -9906, 31233], [0, 0, -14589, 29340], [0, 0, -7622, 31868], [142, 102, -12053, 30469], [0, 0, -16078, 28551], [0, 0, -8396, 31673], [-89, -14, -12870, 30134], [0, 0, -16670, 28210], [0, 0, -8721, 31585]] },
    // x088_sushi_0_384 pinch
    HandFit { centre: [-0.0053494, 0.0225001, 0.0199398], offset: [0.0467129, 0.0498734, 0.0192756], axes: [3, 2, 1], mirror: 1,
        joints: [[5089, -3158, -3596, 32014], [0, 0, -3966, 32526], [0, 0, -2784, 32648], [16, 11, -7707, 31848], [0, 0, -13954, 29647], [0, 0, -7145, 31978], [70, 58, -9337, 31408], [0, 0, -14368, 29449], [0, 0, -7517, 31893], [93, 63, -11986, 30496], [0, 0, -16042, 28571], [0, 0, -8374, 31679], [-129, -37, -12861, 30137], [0, 0, -16612, 28244], [0, 0, -8688, 31594]] },
    // x088_sushi_0_6 pinch
    HandFit { centre: [-0.0450004, -0.0225001, 0.0199398], offset: [0.0467047, 0.0497999, 0.0189298], axes: [3, 2, 1], mirror: 1,
        joints: [[5109, -3118, -3652, 32008], [0, 0, -3979, 32524], [0, 0, -2776, 32649], [16, 11, -7725, 31843], [0, 0, -13957, 29646], [0, 0, -7146, 31978], [76, 62, -9321, 31413], [0, 0, -14350, 29458], [0, 0, -7509, 31895], [102, 67, -11979, 30499], [0, 0, -16034, 28576], [0, 0, -8370, 31680], [-120, -33, -12849, 30143], [0, 0, -16604, 28249], [0, 0, -8684, 31595]] },
    // x088_sushi_0_6144 pinch
    HandFit { centre: [0.0343005, 0.0225001, 0.0199398], offset: [0.0467488, 0.0504818, 0.0238447], axes: [3, 2, 1], mirror: 1,
        joints: [[4971, -3476, -2993, 32061], [0, 0, -3615, 32567], [0, 0, -2732, 32653], [54, 36, -7624, 31868], [0, 0, -13874, 29685], [0, 0, -7113, 31986], [224, 43, -9781, 31272], [0, 0, -14610, 29330], [0, 0, -7664, 31858], [115, 85, -12052, 30470], [0, 0, -16078, 28551], [0, 0, -8399, 31672], [-162, -37, -12838, 30147], [0, 0, -16566, 28271], [0, 0, -8667, 31600]] },
    // x088_sushi_0_96 pinch
    HandFit { centre: [-0.0053494, -0.0225001, 0.0199398], offset: [0.0464281, 0.0503907, 0.0230370], axes: [3, 2, 1], mirror: 1,
        joints: [[4995, -3448, -3109, 32050], [0, 0, -3655, 32563], [0, 0, -2675, 32658], [45, 28, -7678, 31855], [0, 0, -13824, 29708], [0, 0, -7081, 31993], [186, 55, -9777, 31274], [0, 0, -14447, 29410], [0, 0, -7535, 31889], [127, 88, -12131, 30438], [0, 0, -16058, 28562], [0, 0, -8382, 31677], [-167, -50, -12885, 30127], [0, 0, -16574, 28266], [0, 0, -8693, 31593]] },
    // x089_sushi_0_112 pinch
    HandFit { centre: [-0.0470796, 0.0237409, 0.0180879], offset: [0.0460073, 0.0540890, 0.0314612], axes: [-2, 3, 1], mirror: 0,
        joints: [[4820, -4509, -2522, 31996], [0, 0, -3445, 32585], [0, 0, -2774, 32649], [55, 60, -7491, 31899], [0, 0, -13989, 29631], [0, 0, -7153, 31977], [929, 391, -11613, 30623], [0, 0, -15802, 28705], [0, 0, -8148, 31738], [439, 355, -12002, 30485], [0, 0, -16156, 28507], [0, 0, -8456, 31657], [113, 104, -12447, 30311], [0, 0, -16442, 28343], [0, 0, -8621, 31613]] },
    // x089_sushi_0_14 pinch
    HandFit { centre: [-0.0470363, -0.0237557, 0.0180874], offset: [0.0554011, 0.0564950, 0.0261639], axes: [-2, 3, 1], mirror: 0,
        joints: [[4840, -3837, -2606, 32074], [0, 0, -3397, 32590], [0, 0, -2425, 32677], [251, 260, -6392, 32135], [0, 0, -14530, 29369], [0, 0, -7506, 31896], [1021, 531, -13007, 30053], [0, 0, -19315, 26469], [0, 0, -9750, 31283], [518, 304, -12465, 30298], [0, 0, -17486, 27712], [0, 0, -9090, 31481], [-68, 14, -12618, 30240], [0, 0, -16912, 28065], [0, 0, -8836, 31553]] },
    // x089_sushi_0_458752 pinch
    HandFit { centre: [0.0256213, 0.0237409, 0.0180824], offset: [0.0549287, 0.0546434, 0.0262454], axes: [-2, 3, 1], mirror: 0,
        joints: [[4810, -3597, -2454, 32118], [0, 0, -3121, 32618], [0, 0, -2334, 32684], [103, 79, -6352, 32145], [0, 0, -15062, 29100], [0, 0, -7816, 31821], [962, 533, -13167, 29985], [0, 0, -19764, 26136], [0, 0, -9967, 31214], [496, 290, -12654, 30219], [0, 0, -17686, 27584], [0, 0, -9178, 31455], [-94, 2, -12786, 30169], [0, 0, -17081, 27963], [0, 0, -8912, 31532]] },
    // x089_sushi_0_57344 pinch
    HandFit { centre: [0.0255885, -0.0237540, 0.0180483], offset: [0.0513202, 0.0565737, 0.0302991], axes: [-2, 3, 1], mirror: 0,
        joints: [[4942, -3933, -2232, 32075], [0, 0, -3040, 32626], [0, 0, -2469, 32674], [217, 158, -6370, 32141], [0, 0, -14514, 29377], [0, 0, -7371, 31927], [903, 449, -13427, 29872], [0, 0, -18834, 26813], [0, 0, -9460, 31372], [540, 301, -12936, 30099], [0, 0, -17201, 27889], [0, 0, -8920, 31530], [-88, 13, -12864, 30136], [0, 0, -16775, 28148], [0, 0, -8759, 31575]] },
    // x089_sushi_0_7168 pinch
    HandFit { centre: [-0.0108485, 0.0237671, 0.0180495], offset: [0.0519773, 0.0572203, 0.0303204], axes: [-2, 3, 1], mirror: 0,
        joints: [[4657, -4600, -2705, 31992], [0, 0, -3309, 32600], [0, 0, -2488, 32672], [67, 118, -6237, 32168], [0, 0, -14502, 29383], [0, 0, -7449, 31909], [721, 693, -13320, 29921], [0, 0, -18281, 27193], [0, 0, -9160, 31461], [589, 207, -12744, 30181], [0, 0, -17521, 27689], [0, 0, -9115, 31474], [-13, 43, -12717, 30199], [0, 0, -16966, 28033], [0, 0, -8865, 31545]] },
    // x089_sushi_0_896 pinch
    HandFit { centre: [-0.0107116, -0.0237565, 0.0180827], offset: [0.0520542, 0.0561400, 0.0295284], axes: [-2, 3, 1], mirror: 0,
        joints: [[5029, -3665, -2245, 32092], [0, 0, -2948, 32634], [0, 0, -2354, 32682], [176, -49, -6038, 32205], [0, 0, -14863, 29202], [0, 0, -7668, 31857], [1048, 642, -13206, 29963], [0, 0, -18654, 26939], [0, 0, -9415, 31385], [571, 339, -12492, 30285], [0, 0, -16789, 28139], [0, 0, -8728, 31583], [-4, 55, -12539, 30273], [0, 0, -16552, 28279], [0, 0, -8658, 31603]] },
    // x097_lid_0_3 palm
    HandFit { centre: [-0.0000185, -0.0000185, 0.0691146], offset: [0.0262655, 0.0384651, 0.0008248], axes: [2, -3, 1], mirror: 1,
        joints: [[3130, -1293, -530, 32587], [0, 0, -6527, 32110], [0, 0, -1860, 32714], [187, -288, -2594, 32662], [0, 0, -5948, 32223], [0, 0, -2767, 32650], [55, 162, -2627, 32661], [0, 0, -5959, 32221], [0, 0, -2784, 32649], [-22, 240, -2186, 32693], [0, 0, -5584, 32288], [0, 0, -2662, 32659], [-65, 771, -1865, 32705], [0, 0, -5347, 32328], [0, 0, -2598, 32664]] },
    // x102_lid_0_3 pinch
    HandFit { centre: [0.0000001, 0.0000000, 0.2720586], offset: [0.0476443, 0.0567620, 0.0262766], axes: [-2, 3, 1], mirror: 0,
        joints: [[4070, -2659, -3184, 32248], [0, 0, -3640, 32564], [0, 0, -2355, 32682], [53, 37, -6976, 32016], [0, 0, -13959, 29645], [0, 0, -7151, 31977], [688, 256, -11104, 30820], [0, 0, -15768, 28723], [0, 0, -8169, 31732], [354, 237, -12280, 30376], [0, 0, -16417, 28357], [0, 0, -8571, 31626], [-143, -35, -12727, 30194], [0, 0, -16541, 28285], [0, 0, -8714, 31587]] },
    // x103_lid_0_3 pinch
    HandFit { centre: [-0.0000889, 0.0000000, 0.2455566], offset: [0.0474295, 0.0499762, 0.0180212], axes: [-2, 3, 1], mirror: 0,
        joints: [[5188, -2929, -4561, 31896], [0, 0, -4521, 32454], [0, 0, -2884, 32640], [-1, 0, -8174, 31731], [0, 0, -14872, 29197], [0, 0, -7612, 31871], [68, 83, -9829, 31258], [0, 0, -15739, 28739], [0, 0, -8298, 31699], [68, 40, -12156, 30429], [0, 0, -16567, 28270], [0, 0, -8650, 31605], [-222, -85, -13034, 30062], [0, 0, -16698, 28193], [0, 0, -8706, 31589]] },
    // x104_lid_0_3 pinch
    HandFit { centre: [-0.0000941, 0.0000000, 0.3059559], offset: [0.0468974, 0.0522272, 0.0183827], axes: [-2, 3, 1], mirror: 0,
        joints: [[5193, -2783, -4284, 31947], [0, 0, -4849, 32406], [0, 0, -3175, 32613], [-20, -7, -7630, 31866], [0, 0, -14378, 29444], [0, 0, -7392, 31922], [92, 83, -9959, 31217], [0, 0, -14832, 29218], [0, 0, -7786, 31828], [85, 43, -12162, 30426], [0, 0, -16174, 28497], [0, 0, -8445, 31660], [-200, -73, -12974, 30088], [0, 0, -16512, 28302], [0, 0, -8619, 31613]] },
    // x105_lid_0_3 pinch
    HandFit { centre: [-0.0000944, 0.0000000, 0.3074365], offset: [0.0475231, 0.0502200, 0.0193142], axes: [-2, 3, 1], mirror: 0,
        joints: [[5147, -3048, -4250, 31935], [0, 0, -4373, 32474], [0, 0, -2894, 32639], [-7, -4, -7932, 31792], [0, 0, -14689, 29290], [0, 0, -7520, 31892], [160, 115, -9782, 31272], [0, 0, -15734, 28742], [0, 0, -8276, 31705], [116, 72, -12052, 30470], [0, 0, -16546, 28282], [0, 0, -8642, 31607], [-193, -64, -12894, 30123], [0, 0, -16697, 28194], [0, 0, -8718, 31586]] },
    // x106_lid_0_3 pinch
    HandFit { centre: [-0.0000944, 0.0000000, 0.3074365], offset: [0.0475231, 0.0502200, 0.0193142], axes: [-2, 3, 1], mirror: 0,
        joints: [[5147, -3048, -4250, 31935], [0, 0, -4373, 32474], [0, 0, -2894, 32639], [-7, -4, -7932, 31792], [0, 0, -14689, 29290], [0, 0, -7520, 31892], [160, 115, -9782, 31272], [0, 0, -15734, 28742], [0, 0, -8276, 31705], [116, 72, -12052, 30470], [0, 0, -16546, 28282], [0, 0, -8642, 31607], [-193, -64, -12894, 30123], [0, 0, -16697, 28194], [0, 0, -8718, 31586]] },
    // x107_lid_0_3 pinch
    HandFit { centre: [-0.0000850, 0.0000000, 0.2453873], offset: [0.0472047, 0.0508174, 0.0177696], axes: [-2, 3, 1], mirror: 0,
        joints: [[5441, -2426, -4548, 31898], [0, 0, -4724, 32425], [0, 0, -3344, 32596], [-6, -3, -8353, 31684], [0, 0, -14703, 29283], [0, 0, -7511, 31895], [74, 58, -10358, 31087], [0, 0, -15159, 29050], [0, 0, -7935, 31792], [50, 34, -12347, 30352], [0, 0, -16330, 28408], [0, 0, -8521, 31640], [-245, -97, -13134, 30019], [0, 0, -16607, 28247], [0, 0, -8662, 31601]] },
    // x108_lid_0_1 pinch
    HandFit { centre: [0.0000002, 0.0000005, 0.2883260], offset: [0.0468160, 0.0500708, 0.0185078], axes: [3, 2, 1], mirror: 1,
        joints: [[4652, -3560, -4676, 31898], [0, 0, -4508, 32455], [0, 0, -2816, 32646], [-6, -3, -8276, 31705], [0, 0, -14624, 29323], [0, 0, -7493, 31899], [95, 78, -10067, 31182], [0, 0, -15385, 28931], [0, 0, -8173, 31731], [71, 46, -12246, 30393], [0, 0, -16393, 28372], [0, 0, -8568, 31627], [-262, -103, -13089, 30038], [0, 0, -16641, 28227], [0, 0, -8689, 31594]] },
    // x109_lid_0_1 pinch
    HandFit { centre: [-0.0000005, 0.0000000, 0.2131729], offset: [0.0460632, 0.0521498, 0.0202325], axes: [-2, 3, 1], mirror: 0,
        joints: [[5368, -2732, -4600, 31878], [0, 0, -4695, 32429], [0, 0, -3084, 32622], [-7, -3, -8594, 31620], [0, 0, -14492, 29388], [0, 0, -7380, 31925], [237, 184, -11104, 30827], [0, 0, -15303, 28974], [0, 0, -7868, 31808], [72, 82, -12274, 30381], [0, 0, -16234, 28463], [0, 0, -8467, 31654], [-292, -95, -12921, 30110], [0, 0, -16579, 28263], [0, 0, -8663, 31601]] },
    // x110_nozzle_0_96 wrap
    HandFit { centre: [0.1070000, -0.0490000, 0.0930000], offset: [0.0290222, 0.0292572, 0.0198761], axes: [1, -2, 3], mirror: 1,
        joints: [[-203, -5994, -2879, 32085], [0, 0, -13563, 29828], [0, 0, -7531, 31890], [-167, -37, -11672, 30617], [0, 0, -20059, 25910], [0, 0, -10658, 30985], [348, 127, -12037, 30474], [0, 0, -20174, 25820], [0, 0, -10745, 30955], [-314, 192, -10349, 31088], [0, 0, -19864, 26059], [0, 0, -10799, 30936], [121, 2, -12199, 30411], [0, 0, 23476, -22860], [0, 0, -12725, 30195]] },
    // x111_lid_0_1 pinch
    HandFit { centre: [0.0000000, 0.0639995, 0.2499995], offset: [0.0458774, 0.0509641, 0.0254052], axes: [3, 2, 1], mirror: 0,
        joints: [[4560, -3926, -2701, 32096], [0, 0, -3321, 32598], [0, 0, -2866, 32641], [170, 99, -7234, 31958], [0, 0, -13410, 29897], [0, 0, -6766, 32061], [371, 108, -9867, 31244], [0, 0, -14531, 29369], [0, 0, -7564, 31882], [237, 147, -11994, 30492], [0, 0, -16007, 28591], [0, 0, -8355, 31684], [-76, 8, -12660, 30222], [0, 0, -16474, 28325], [0, 0, -8627, 31611]] },
    // x115_lid_0_1 pinch
    HandFit { centre: [0.0000000, 0.0000000, 0.1527833], offset: [0.0464404, 0.0505557, 0.0193953], axes: [-2, 3, 1], mirror: 0,
        joints: [[4760, -3981, -4540, 31852], [0, 0, -4426, 32467], [0, 0, -2713, 32654], [5, 3, -8191, 31727], [0, 0, -14455, 29406], [0, 0, -7371, 31927], [209, 77, -10220, 31132], [0, 0, -15087, 29087], [0, 0, -7771, 31832], [109, 84, -12202, 30410], [0, 0, -16271, 28442], [0, 0, -8479, 31651], [-160, -50, -12990, 30082], [0, 0, -16689, 28198], [0, 0, -8720, 31585]] },
    // x116_lid_0_1 pinch
    HandFit { centre: [0.0000000, 0.0000000, 0.1527833], offset: [0.0464404, 0.0505557, 0.0193953], axes: [-2, 3, 1], mirror: 0,
        joints: [[4760, -3981, -4540, 31852], [0, 0, -4426, 32467], [0, 0, -2713, 32654], [5, 3, -8191, 31727], [0, 0, -14455, 29406], [0, 0, -7371, 31927], [209, 77, -10220, 31132], [0, 0, -15087, 29087], [0, 0, -7771, 31832], [109, 84, -12202, 30410], [0, 0, -16271, 28442], [0, 0, -8479, 31651], [-160, -50, -12990, 30082], [0, 0, -16689, 28198], [0, 0, -8720, 31585]] },
    // x118_lid_0_1 pinch
    HandFit { centre: [0.0000000, -0.0000000, 0.0126499], offset: [0.0458527, 0.0512363, 0.0189501], axes: [-2, 3, 1], mirror: 0,
        joints: [[5119, -3041, -4808, 31861], [0, 0, -4725, 32425], [0, 0, -3058, 32624], [-4, -2, -8675, 31598], [0, 0, -14634, 29318], [0, 0, -7462, 31906], [68, 54, -10832, 30925], [0, 0, -15221, 29017], [0, 0, -7914, 31797], [-64, 2, -12332, 30358], [0, 0, -16197, 28484], [0, 0, -8453, 31658], [-298, -120, -13273, 29957], [0, 0, -16644, 28225], [0, 0, -8680, 31597]] },
    // x128_lid_0_3 pinch
    HandFit { centre: [-0.0641999, 0.0000000, -0.1433901], offset: [0.0478695, 0.0560800, 0.0236101], axes: [2, 1, 3], mirror: 0,
        joints: [[5576, -2903, -3826, 31930], [0, 0, -4372, 32474], [0, 0, -2924, 32636], [-31, -24, -7687, 31853], [0, 0, -14513, 29378], [0, 0, -7450, 31909], [734, 546, -11455, 30686], [0, 0, -16356, 28393], [0, 0, -8465, 31655], [400, 274, -11951, 30506], [0, 0, -16383, 28378], [0, 0, -8570, 31626], [14, 53, -12476, 30299], [0, 0, -16413, 28360], [0, 0, -8589, 31621]] },
    // x129_lid_0_3 pinch
    HandFit { centre: [-0.0641999, 0.0000000, -0.1433901], offset: [0.0478695, 0.0560800, 0.0236101], axes: [2, 1, 3], mirror: 0,
        joints: [[5576, -2903, -3826, 31930], [0, 0, -4372, 32474], [0, 0, -2924, 32636], [-31, -24, -7687, 31853], [0, 0, -14513, 29378], [0, 0, -7450, 31909], [734, 546, -11455, 30686], [0, 0, -16356, 28393], [0, 0, -8465, 31655], [400, 274, -11951, 30506], [0, 0, -16383, 28378], [0, 0, -8570, 31626], [14, 53, -12476, 30299], [0, 0, -16413, 28360], [0, 0, -8589, 31621]] },
    // x130_lid_0_3 pinch
    HandFit { centre: [-0.0641999, 0.0000000, -0.1433901], offset: [0.0478695, 0.0560800, 0.0236101], axes: [2, 1, 3], mirror: 0,
        joints: [[5576, -2903, -3826, 31930], [0, 0, -4372, 32474], [0, 0, -2924, 32636], [-31, -24, -7687, 31853], [0, 0, -14513, 29378], [0, 0, -7450, 31909], [734, 546, -11455, 30686], [0, 0, -16356, 28393], [0, 0, -8465, 31655], [400, 274, -11951, 30506], [0, 0, -16383, 28378], [0, 0, -8570, 31626], [14, 53, -12476, 30299], [0, 0, -16413, 28360], [0, 0, -8589, 31621]] },
    // x131_lid_0_3 pinch
    HandFit { centre: [0.0806052, -0.0159998, 0.0120001], offset: [0.0453059, 0.0508226, 0.0176857], axes: [-2, 3, 1], mirror: 0,
        joints: [[5152, -2813, -5568, 31752], [0, 0, -5126, 32364], [0, 0, -3021, 32627], [-1, 0, -9169, 31458], [0, 0, -15046, 29108], [0, 0, -7673, 31856], [72, 71, -11240, 30779], [0, 0, -15730, 28744], [0, 0, -8197, 31725], [-31, -6, -12544, 30271], [0, 0, -16487, 28317], [0, 0, -8601, 31618], [-333, -134, -13241, 29971], [0, 0, -16610, 28245], [0, 0, -8654, 31603]] },
    // x132_lid_0_3 pinch
    HandFit { centre: [0.0806052, -0.0159998, 0.0120001], offset: [0.0453059, 0.0508226, 0.0176857], axes: [-2, 3, 1], mirror: 0,
        joints: [[5152, -2813, -5568, 31752], [0, 0, -5126, 32364], [0, 0, -3021, 32627], [-1, 0, -9169, 31458], [0, 0, -15046, 29108], [0, 0, -7673, 31856], [72, 71, -11240, 30779], [0, 0, -15730, 28744], [0, 0, -8197, 31725], [-31, -6, -12544, 30271], [0, 0, -16487, 28317], [0, 0, -8601, 31618], [-333, -134, -13241, 29971], [0, 0, -16610, 28245], [0, 0, -8654, 31603]] },
    // x133_lid_0_7 pinch
    HandFit { centre: [0.0373607, -0.0003669, -0.0459942], offset: [0.0547573, 0.0434638, 0.0168986], axes: [2, 1, 3], mirror: 0,
        joints: [[5801, -169, 262, 32248], [0, 0, -2440, 32676], [0, 0, -2702, 32655], [-3, 0, -5478, 32306], [0, 0, -11977, 30500], [0, 0, -6220, 32171], [-97, -93, -6269, 32161], [0, 0, -12114, 30446], [0, 0, -6420, 32132], [-563, -432, -5004, 32375], [0, 0, -11964, 30505], [0, 0, -6518, 32112], [222, 149, -9162, 31459], [0, 0, -14535, 29367], [0, 0, -7767, 31833]] },
    // x134_lid_0_7 pinch
    HandFit { centre: [0.0373607, -0.0003669, -0.0459939], offset: [0.0539447, 0.0434900, 0.0159541], axes: [2, 1, 3], mirror: 0,
        joints: [[5664, -237, 397, 32270], [0, 0, -2729, 32653], [0, 0, -3309, 32599], [71, 54, -5385, 32321], [0, 0, -11978, 30499], [0, 0, -6224, 32171], [-100, -81, -6136, 32187], [0, 0, -12217, 30404], [0, 0, -6526, 32111], [-542, -425, -4954, 32383], [0, 0, -11836, 30555], [0, 0, -6428, 32130], [325, 237, -8654, 31601], [0, 0, -14179, 29540], [0, 0, -7550, 31885]] },
    // x136_food_0_1 palm
    HandFit { centre: [-0.0004213, -0.0049687, 0.0051324], offset: [0.0167953, 0.0368012, 0.0118033], axes: [2, -3, 1], mirror: 1,
        joints: [[1817, -493, -4312, 32427], [0, 0, -7940, 31790], [0, 0, -1947, 32709], [150, -394, -3228, 32605], [0, 0, -7405, 31919], [0, 0, -3381, 32592], [81, 193, -3251, 32605], [0, 0, -7369, 31928], [0, 0, -3386, 32592], [-173, -70, -2880, 32640], [0, 0, -6807, 32052], [0, 0, -3174, 32613], [-189, 506, -2736, 32648], [0, 0, -6462, 32123], [0, 0, -3049, 32625]] },
    // x137_food_0_1 palm
    HandFit { centre: [-0.0007341, -0.0049559, 0.0051314], offset: [0.0233960, 0.0277990, 0.0121109], axes: [2, -3, 1], mirror: 1,
        joints: [[4409, -319, -4121, 32205], [0, 0, -8281, 31703], [0, 0, -1923, 32711], [132, -470, -5100, 32364], [0, 0, -8162, 31734], [0, 0, -3651, 32563], [89, 192, -5112, 32365], [0, 0, -8154, 31736], [0, 0, -3656, 32562], [-99, 74, -4466, 32461], [0, 0, -7522, 31892], [0, 0, -3431, 32587], [-222, 582, -4008, 32515], [0, 0, -7096, 31990], [0, 0, -3299, 32601]] },
    // x138_food_0_1 palm
    HandFit { centre: [-0.0011000, -0.0049793, 0.0051324], offset: [0.0231658, 0.0281586, 0.0113497], axes: [2, -3, 1], mirror: 1,
        joints: [[4370, -36, -4716, 32130], [0, 0, -7852, 31812], [0, 0, -2058, 32702], [128, -472, -4900, 32395], [0, 0, -8138, 31740], [0, 0, -3645, 32564], [123, 238, -4913, 32395], [0, 0, -8126, 31743], [0, 0, -3648, 32563], [-96, 77, -4265, 32488], [0, 0, -7490, 31899], [0, 0, -3422, 32588], [-196, 617, -3814, 32538], [0, 0, -7058, 31998], [0, 0, -3288, 32602]] },
    // x139_food_0_1 palm
    HandFit { centre: [-0.0006893, -0.0049850, 0.0051324], offset: [0.0171011, 0.0365683, 0.0121137], axes: [2, -3, 1], mirror: 1,
        joints: [[1602, -543, -4124, 32462], [0, 0, -7752, 31837], [0, 0, -1998, 32706], [107, -455, -3356, 32591], [0, 0, -7416, 31917], [0, 0, -3384, 32592], [27, 102, -3467, 32583], [0, 0, -7410, 31918], [0, 0, -3391, 32591], [-170, -71, -2965, 32632], [0, 0, -6826, 32048], [0, 0, -3181, 32612], [-187, 505, -2787, 32644], [0, 0, -6478, 32120], [0, 0, -3056, 32624]] },
    // x149_food_0_2 palm
    HandFit { centre: [0.0000127, 0.0000000, 0.0056497], offset: [0.0215188, 0.0341282, 0.0074051], axes: [2, -3, 1], mirror: 1,
        joints: [[2386, 87, -5969, 32130], [0, 0, -8225, 31718], [0, 0, -2059, 32702], [302, -101, -2956, 32632], [0, 0, -6468, 32122], [0, 0, -2989, 32630], [-10, -81, -3118, 32618], [0, 0, -6552, 32105], [0, 0, -3029, 32627], [-167, -91, -2845, 32643], [0, 0, -6190, 32177], [0, 0, -2902, 32638], [-201, 436, -2816, 32642], [0, 0, -5988, 32215], [0, 0, -2830, 32645]] },
    // x149_seal_0_1 pinch
    HandFit { centre: [-0.0386733, 0.0000000, 0.0058328], offset: [0.0532238, 0.0566606, 0.0275138], axes: [3, 2, 1], mirror: 1,
        joints: [[4625, -4755, -3821, 31860], [0, 0, -3914, 32532], [0, 0, -2819, 32646], [643, 409, -6910, 32021], [0, 0, -14779, 29245], [0, 0, -7983, 31780], [604, 435, -12947, 30091], [0, 0, -19528, 26312], [0, 0, -9926, 31227], [399, 157, -12947, 30098], [0, 0, -17921, 27432], [0, 0, -9322, 31413], [-325, -114, -13043, 30057], [0, 0, -17129, 27933], [0, 0, -8920, 31529]] },
    // x151_lid_0_3 pinch
    HandFit { centre: [0.0000000, 0.0000000, 0.2380001], offset: [0.0463993, 0.0530876, 0.0271686], axes: [3, 2, 1], mirror: 1,
        joints: [[4835, -3698, -2096, 32128], [0, 0, -3467, 32583], [0, 0, -2868, 32641], [55, 38, -7357, 31930], [0, 0, -13707, 29762], [0, 0, -7025, 32005], [769, 378, -10998, 30854], [0, 0, -15524, 28856], [0, 0, -8050, 31763], [500, 318, -12176, 30415], [0, 0, -16301, 28425], [0, 0, -8515, 31641], [143, 116, -12582, 30254], [0, 0, -16478, 28322], [0, 0, -8631, 31610]] },
    // x152_lid_0_7 pinch
    HandFit { centre: [-0.0001778, 0.0000000, 0.2180416], offset: [0.0556731, 0.0588004, 0.0154986], axes: [-2, 3, 1], mirror: 0,
        joints: [[4607, -4665, -3431, 31921], [0, 0, -3887, 32536], [0, 0, -2919, 32637], [39, 33, -6414, 32133], [0, 0, -14445, 29411], [0, 0, -7355, 31931], [56, 31, -13069, 30048], [0, 0, -20163, 25829], [0, 0, -10481, 31045], [-83, -73, -13285, 29953], [0, 0, -18234, 27225], [0, 0, -9493, 31362], [-130, -40, -13230, 29977], [0, 0, -17365, 27787], [0, 0, -9046, 31494]] },
    // x153_lid_0_3 pinch
    HandFit { centre: [-0.0006851, 0.0000638, 0.2966492], offset: [0.0517399, 0.0569503, 0.0263041], axes: [-2, 3, 1], mirror: 0,
        joints: [[4844, -3540, -2032, 32149], [0, 0, -3159, 32614], [0, 0, -2661, 32659], [137, 132, -6017, 32209], [0, 0, -13937, 29655], [0, 0, -7075, 31994], [891, 412, -13536, 29824], [0, 0, -19124, 26607], [0, 0, -9800, 31267], [231, 226, -12146, 30431], [0, 0, -17281, 27839], [0, 0, -8972, 31515], [-50, 1, -12964, 30093], [0, 0, -16967, 28032], [0, 0, -8834, 31554]] },
    // x154_lid_0_1 pinch
    HandFit { centre: [0.0001134, 0.0000000, 0.2582400], offset: [0.0458323, 0.0514266, 0.0228475], axes: [-2, 3, 1], mirror: 0,
        joints: [[5093, -3144, -3988, 31968], [0, 0, -4161, 32502], [0, 0, -2815, 32646], [46, 35, -8312, 31695], [0, 0, -14452, 29408], [0, 0, -7379, 31925], [471, 170, -11195, 30791], [0, 0, -15410, 28917], [0, 0, -7972, 31782], [151, 134, -12162, 30425], [0, 0, -16038, 28574], [0, 0, -8373, 31679], [-156, -41, -12854, 30140], [0, 0, -16372, 28384], [0, 0, -8552, 31631]] },
    // x155_lid_0_3 pinch
    HandFit { centre: [-0.0106435, 0.0007637, 0.2531387], offset: [0.0482351, 0.0549953, 0.0285910], axes: [3, 2, 1], mirror: 1,
        joints: [[3770, -5207, -2273, 32050], [0, 0, -3153, 32615], [0, 0, -2155, 32696], [260, 235, -5613, 32281], [0, 0, -14319, 29473], [0, 0, -7734, 31841], [1515, 717, -10983, 30826], [0, 0, -16118, 28529], [0, 0, -8363, 31682], [625, 475, -10724, 30952], [0, 0, -15871, 28667], [0, 0, -8373, 31679], [451, 287, -11583, 30647], [0, 0, -16218, 28472], [0, 0, -8545, 31633]] },
    // x156_lid_0_3 pinch
    HandFit { centre: [0.0000001, 0.0000000, 0.2635202], offset: [0.0480925, 0.0573646, 0.0256292], axes: [-2, 3, 1], mirror: 0,
        joints: [[4933, -3726, -3697, 31966], [0, 0, -3976, 32525], [0, 0, -2766, 32650], [49, 34, -6746, 32065], [0, 0, -14292, 29486], [0, 0, -7333, 31936], [305, 155, -10923, 30891], [0, 0, -15985, 28604], [0, 0, -8284, 31703], [59, 89, -12193, 30414], [0, 0, -16488, 28316], [0, 0, -8606, 31617], [-280, -101, -12963, 30092], [0, 0, -16675, 28207], [0, 0, -8703, 31590]] },
    // x157_lid_0_7 pinch
    HandFit { centre: [0.0000098, 0.0000000, 0.2729755], offset: [0.0495575, 0.0557538, 0.0276790], axes: [-2, 3, 1], mirror: 0,
        joints: [[4713, -4023, -2142, 32104], [0, 0, -3298, 32601], [0, 0, -2775, 32649], [151, 98, -6470, 32121], [0, 0, -13983, 29634], [0, 0, -7143, 31979], [1058, 303, -13452, 29858], [0, 0, -18122, 27300], [0, 0, -9310, 31417], [443, 322, -12446, 30306], [0, 0, -17106, 27947], [0, 0, -8902, 31535], [28, 58, -12820, 30155], [0, 0, -16893, 28077], [0, 0, -8823, 31557]] },
    // x184_lid_0_3 pinch
    HandFit { centre: [-0.0632916, 0.0000000, -0.0545684], offset: [0.0496809, 0.0548109, 0.0248331], axes: [2, 1, 3], mirror: 0,
        joints: [[5138, -3173, -3434, 32022], [0, 0, -3818, 32544], [0, 0, -2700, 32656], [190, 153, -7945, 31788], [0, 0, -15027, 29118], [0, 0, -7725, 31843], [537, 429, -13952, 29640], [0, 0, -18965, 26721], [0, 0, -9555, 31343], [391, 128, -13455, 29874], [0, 0, -17333, 27807], [0, 0, -8963, 31517], [-212, -63, -13441, 29883], [0, 0, -16955, 28039], [0, 0, -8827, 31556]] },
    // x185_lid_0_3 pinch
    HandFit { centre: [-0.0632916, 0.0000000, -0.0545684], offset: [0.0496809, 0.0548109, 0.0248331], axes: [2, 1, 3], mirror: 0,
        joints: [[5138, -3173, -3434, 32022], [0, 0, -3818, 32544], [0, 0, -2700, 32656], [190, 153, -7945, 31788], [0, 0, -15027, 29118], [0, 0, -7725, 31843], [537, 429, -13952, 29640], [0, 0, -18965, 26721], [0, 0, -9555, 31343], [391, 128, -13455, 29874], [0, 0, -17333, 27807], [0, 0, -8963, 31517], [-212, -63, -13441, 29883], [0, 0, -16955, 28039], [0, 0, -8827, 31556]] },
    // x187_lid_0_1 pinch
    HandFit { centre: [-0.0023509, 0.0000000, 0.1565924], offset: [0.0460697, 0.0525709, 0.0279226], axes: [3, 2, 1], mirror: 1,
        joints: [[4843, -3894, -2898, 32042], [0, 0, -3550, 32574], [0, 0, -2700, 32656], [459, 403, -7709, 31841], [0, 0, -14103, 29577], [0, 0, -7187, 31969], [210, 68, -11440, 30704], [0, 0, -15655, 28785], [0, 0, -8111, 31747], [82, 29, -12645, 30229], [0, 0, -16431, 28350], [0, 0, -8564, 31628], [-320, -124, -13221, 29980], [0, 0, -16607, 28247], [0, 0, -8659, 31602]] },
    // x188_lid_0_1 pinch
    HandFit { centre: [0.0001543, 0.0001858, 0.1573029], offset: [0.0458083, 0.0510274, 0.0224004], axes: [3, 2, 1], mirror: 1,
        joints: [[4888, -3559, -3507, 32013], [0, 0, -3902, 32534], [0, 0, -2929, 32636], [57, 41, -7617, 31869], [0, 0, -13826, 29707], [0, 0, -7099, 31989], [184, 108, -10068, 31181], [0, 0, -14761, 29254], [0, 0, -7678, 31855], [121, 92, -12151, 30430], [0, 0, -16141, 28515], [0, 0, -8423, 31666], [-139, -40, -12930, 30108], [0, 0, -16607, 28247], [0, 0, -8681, 31596]] },
    // x189_lid_0_3 pinch
    HandFit { centre: [-0.0632916, 0.0000000, -0.0545684], offset: [0.0496809, 0.0548109, 0.0248331], axes: [2, 1, 3], mirror: 0,
        joints: [[5138, -3173, -3434, 32022], [0, 0, -3818, 32544], [0, 0, -2700, 32656], [190, 153, -7945, 31788], [0, 0, -15027, 29118], [0, 0, -7725, 31843], [537, 429, -13952, 29640], [0, 0, -18965, 26721], [0, 0, -9555, 31343], [391, 128, -13455, 29874], [0, 0, -17333, 27807], [0, 0, -8963, 31517], [-212, -63, -13441, 29883], [0, 0, -16955, 28039], [0, 0, -8827, 31556]] },
    // x193_food_0_6 pinch
    HandFit { centre: [0.0000000, 0.0000078, -0.1049655], offset: [0.0518597, 0.0574930, 0.0200983], axes: [2, 1, 3], mirror: 0,
        joints: [[4853, -4731, -2805, 31935], [0, 0, -3720, 32555], [0, 0, -2685, 32657], [52, 291, -7136, 31979], [0, 0, -14092, 29582], [0, 0, -7168, 31973], [241, 129, -13308, 29942], [0, 0, -19328, 26460], [0, 0, -9907, 31233], [40, 20, -13228, 29978], [0, 0, -17776, 27526], [0, 0, -9240, 31437], [-89, -25, -13111, 30030], [0, 0, -17059, 27976], [0, 0, -8887, 31539]] },
    // x193_seal_0_1 pinch
    HandFit { centre: [-0.0289157, 0.0000002, 0.0067639], offset: [0.0493862, 0.0535288, 0.0322259], axes: [3, 2, 1], mirror: 1,
        joints: [[4724, -4181, -3948, 31911], [0, 0, -4053, 32515], [0, 0, -2834, 32644], [110, 152, -8431, 31663], [0, 0, -14330, 29467], [0, 0, -7281, 31948], [935, 916, -13271, 29931], [0, 0, -18401, 27113], [0, 0, -9208, 31447], [381, 229, -11944, 30509], [0, 0, -16497, 28311], [0, 0, -8604, 31617], [-81, 8, -12428, 30319], [0, 0, -16422, 28355], [0, 0, -8593, 31620]] },
    // x194_lid_0_3 palm
    HandFit { centre: [0.0000000, 0.0000000, 0.1333624], offset: [0.0289490, 0.0430564, -0.0084974], axes: [2, -3, 1], mirror: 1,
        joints: [[2217, -2412, -441, 32600], [0, 0, -6610, 32093], [0, 0, -1651, 32725], [136, -331, -1812, 32715], [0, 0, -5077, 32371], [0, 0, -2407, 32678], [48, 162, -1831, 32715], [0, 0, -5075, 32372], [0, 0, -2418, 32678], [8, 305, -1398, 32736], [0, 0, -4825, 32410], [0, 0, -2364, 32682], [-32, 852, -1194, 32734], [0, 0, -4735, 32423], [0, 0, -2373, 32681]] },
    // x195_lid_0_1 pinch
    HandFit { centre: [0.0000000, 0.0000000, 0.2087947], offset: [0.0461973, 0.0544486, 0.0234749], axes: [1, -2, 3], mirror: 1,
        joints: [[5138, -3081, -4223, 31937], [0, 0, -4371, 32474], [0, 0, -2932, 32636], [59, 34, -9010, 31504], [0, 0, -14891, 29188], [0, 0, -7581, 31878], [598, 336, -13094, 30029], [0, 0, -16615, 28242], [0, 0, -8519, 31640], [199, 150, -12555, 30265], [0, 0, -16540, 28286], [0, 0, -8640, 31607], [-232, -76, -13005, 30075], [0, 0, -16534, 28290], [0, 0, -8627, 31611]] },
    // x197_lid_0_1 pinch
    HandFit { centre: [0.0000271, 0.0000271, 0.0125002], offset: [0.0455834, 0.0517025, 0.0200810], axes: [-2, 3, 1], mirror: 0,
        joints: [[5294, -2604, -4623, 31898], [0, 0, -4663, 32433], [0, 0, -2926, 32636], [-4, -2, -8544, 31633], [0, 0, -14576, 29347], [0, 0, -7386, 31924], [272, 174, -11025, 30855], [0, 0, -15449, 28897], [0, 0, -7696, 31850], [132, 85, -12372, 30341], [0, 0, -16213, 28475], [0, 0, -8412, 31669], [-236, -73, -12991, 30081], [0, 0, -16422, 28355], [0, 0, -8560, 31629]] },
    // x198_lid_0_7 pinch
    HandFit { centre: [0.0646250, 0.0000000, -0.1422747], offset: [0.0477206, 0.0518743, 0.0212076], axes: [2, 1, 3], mirror: 0,
        joints: [[5222, -2746, -4588, 31903], [0, 0, -4621, 32440], [0, 0, -3047, 32625], [-38, -13, -8555, 31630], [0, 0, -15446, 28898], [0, 0, -7950, 31788], [477, 215, -10477, 31043], [0, 0, -15970, 28612], [0, 0, -8390, 31675], [308, 196, -12185, 30415], [0, 0, -16611, 28245], [0, 0, -8680, 31596], [-1, 33, -12838, 30147], [0, 0, -16746, 28165], [0, 0, -8753, 31576]] },
    // x207_lid_0_1 pinch
    HandFit { centre: [0.0000000, 0.0000000, 0.3065132], offset: [0.0462624, 0.0505921, 0.0189450], axes: [3, 2, 1], mirror: 1,
        joints: [[5142, -3089, -4421, 31908], [0, 0, -4467, 32461], [0, 0, -2918, 32637], [-6, -3, -8232, 31716], [0, 0, -14505, 29381], [0, 0, -7416, 31917], [106, 71, -10256, 31120], [0, 0, -15175, 29041], [0, 0, -7942, 31790], [62, 42, -12277, 30380], [0, 0, -16281, 28436], [0, 0, -8497, 31646], [-226, -86, -13080, 30042], [0, 0, -16580, 28263], [0, 0, -8650, 31605]] },
    // x209_lid_0_3 pinch
    HandFit { centre: [0.0000002, 0.0000000, 0.1789748], offset: [0.0456343, 0.0512020, 0.0217778], axes: [3, 2, 1], mirror: 1,
        joints: [[5157, -2967, -4052, 31967], [0, 0, -4264, 32488], [0, 0, -2902, 32638], [44, 26, -8348, 31686], [0, 0, -14276, 29493], [0, 0, -7290, 31946], [193, 98, -10719, 30963], [0, 0, -14989, 29138], [0, 0, -7788, 31828], [18, 49, -12193, 30414], [0, 0, -15986, 28603], [0, 0, -8345, 31686], [-277, -107, -12996, 30078], [0, 0, -16326, 28410], [0, 0, -8517, 31641]] },
    // x210_lid_0_1 pinch
    HandFit { centre: [-0.0003700, 0.0000000, 0.2615274], offset: [0.0466667, 0.0504089, 0.0209107], axes: [3, 2, 1], mirror: 1,
        joints: [[5083, -3209, -4082, 31951], [0, 0, -4269, 32488], [0, 0, -2855, 32642], [276, 219, -8110, 31746], [0, 0, -14360, 29453], [0, 0, -7371, 31927], [68, 46, -10498, 31040], [0, 0, -15175, 29041], [0, 0, -7928, 31793], [12, 22, -12352, 30350], [0, 0, -16367, 28387], [0, 0, -8541, 31634], [-276, -116, -13266, 29960], [0, 0, -16819, 28121], [0, 0, -8787, 31567]] },
    // x211_lid_0_1 pinch
    HandFit { centre: [0.0000001, 0.0000000, 0.2094525], offset: [0.0459551, 0.0500145, 0.0215394], axes: [-2, 3, 1], mirror: 0,
        joints: [[5059, -3287, -3171, 32050], [0, 0, -3691, 32558], [0, 0, -2693, 32656], [-11, -6, -7463, 31906], [0, 0, -13714, 29759], [0, 0, -7014, 32008], [79, 37, -9537, 31348], [0, 0, -14459, 29404], [0, 0, -7472, 31904], [76, 55, -12052, 30470], [0, 0, -16067, 28557], [0, 0, -8374, 31679], [-177, -53, -12883, 30128], [0, 0, -16598, 28252], [0, 0, -8678, 31597]] },
    // x212_lid_0_7 pinch
    HandFit { centre: [-0.0003663, 0.0000000, 0.2631755], offset: [0.0462646, 0.0528774, 0.0248300], axes: [-2, 3, 1], mirror: 0,
        joints: [[5224, -3306, -3127, 32026], [0, 0, -3897, 32534], [0, 0, -2846, 32643], [31, 20, -7900, 31800], [0, 0, -14222, 29520], [0, 0, -7267, 31951], [596, 421, -11075, 30830], [0, 0, -15507, 28865], [0, 0, -8034, 31767], [402, 264, -12313, 30362], [0, 0, -16367, 28387], [0, 0, -8529, 31638], [-236, -94, -12994, 30079], [0, 0, -16681, 28203], [0, 0, -8765, 31573]] },
    // x213_lid_0_1 pinch
    HandFit { centre: [-0.0030916, 0.0000000, 0.2025042], offset: [0.0492619, 0.0536300, 0.0293348], axes: [2, 1, 3], mirror: 0,
        joints: [[4963, -3628, -2972, 32048], [0, 0, -3505, 32579], [0, 0, -2598, 32664], [190, 160, -6913, 32029], [0, 0, -14319, 29473], [0, 0, -7331, 31936], [772, 560, -12567, 30246], [0, 0, -18035, 27357], [0, 0, -9209, 31446], [473, 215, -12505, 30283], [0, 0, -16737, 28170], [0, 0, -8701, 31591], [-81, 8, -12702, 30205], [0, 0, -16539, 28287], [0, 0, -8636, 31608]] },
    // x216_lid_0_1 pinch
    HandFit { centre: [0.0000002, 0.0000000, 0.3065404], offset: [0.0462617, 0.0505914, 0.0189440], axes: [3, 2, 1], mirror: 1,
        joints: [[5142, -3089, -4421, 31908], [0, 0, -4468, 32461], [0, 0, -2918, 32637], [-6, -3, -8232, 31716], [0, 0, -14505, 29382], [0, 0, -7416, 31917], [106, 71, -10257, 31120], [0, 0, -15175, 29041], [0, 0, -7942, 31790], [62, 42, -12277, 30380], [0, 0, -16281, 28436], [0, 0, -8497, 31646], [-226, -86, -13080, 30042], [0, 0, -16580, 28263], [0, 0, -8650, 31605]] },
    // x218_food_0_2 pinch
    HandFit { centre: [0.0000000, 0.0000000, 0.1059996], offset: [0.0468547, 0.0536926, 0.0187207], axes: [3, 2, 1], mirror: 1,
        joints: [[5174, -3065, -5351, 31763], [0, 0, -5261, 32342], [0, 0, -3462, 32584], [-11, -7, -9323, 31413], [0, 0, -15400, 28922], [0, 0, -7840, 31815], [137, 128, -11210, 30789], [0, 0, -16132, 28521], [0, 0, -8370, 31680], [-48, -2, -12282, 30378], [0, 0, -16411, 28361], [0, 0, -8561, 31629], [-374, -151, -13119, 30023], [0, 0, -16523, 28296], [0, 0, -8604, 31617]] },
    // x218_seal_0_1 pinch
    HandFit { centre: [-0.0161738, 0.0000000, 0.1227792], offset: [0.0491880, 0.0549098, 0.0329204], axes: [3, 2, 1], mirror: 1,
        joints: [[4847, -3854, -4016, 31925], [0, 0, -4102, 32509], [0, 0, -2782, 32649], [-29, -17, -8388, 31675], [0, 0, -14231, 29515], [0, 0, -7143, 31979], [852, 533, -13216, 29967], [0, 0, -18770, 26858], [0, 0, -9445, 31376], [506, 276, -12754, 30178], [0, 0, -17113, 27943], [0, 0, -8879, 31541], [-65, 15, -12819, 30155], [0, 0, -16766, 28153], [0, 0, -8751, 31577]] },
    // x221_food_0_2 pinch
    HandFit { centre: [0.0001163, -0.0009711, 0.0619379], offset: [0.0460236, 0.0499197, 0.0189967], axes: [3, 1, -2], mirror: 2,
        joints: [[5060, -3217, -3866, 31981], [0, 0, -4094, 32510], [0, 0, -2837, 32644], [4, 3, -7947, 31789], [0, 0, -14175, 29542], [0, 0, -7248, 31955], [81, 55, -9785, 31272], [0, 0, -14679, 29295], [0, 0, -7685, 31853], [75, 55, -12138, 30436], [0, 0, -16158, 28506], [0, 0, -8434, 31663], [-156, -52, -13001, 30077], [0, 0, -16655, 28219], [0, 0, -8702, 31590]] },
    // x221_food_1_2 pinch
    HandFit { centre: [-0.0188265, -0.0006845, 0.0299369], offset: [0.0495581, 0.0543601, 0.0261834], axes: [1, 3, 2], mirror: 2,
        joints: [[6068, -4123, -3268, 31767], [0, 0, -3729, 32554], [0, 0, -2665, 32658], [85, 110, -6834, 32046], [0, 0, -14098, 29579], [0, 0, -7339, 31934], [1036, 366, -11921, 30502], [0, 0, -16003, 28593], [0, 0, -8228, 31717], [542, 337, -12217, 30398], [0, 0, -16282, 28435], [0, 0, -8503, 31644], [-58, 18, -12390, 30334], [0, 0, -16295, 28428], [0, 0, -8597, 31619]] },
    // x221_food_2_2 pinch
    HandFit { centre: [0.0188859, -0.0006245, 0.0299369], offset: [0.0476063, 0.0526379, 0.0257829], axes: [3, 1, -2], mirror: 2,
        joints: [[4886, -3726, -3255, 32021], [0, 0, -3688, 32559], [0, 0, -2618, 32662], [299, 167, -7057, 31996], [0, 0, -14434, 29417], [0, 0, -7518, 31893], [528, 220, -10595, 31002], [0, 0, -15551, 28842], [0, 0, -8107, 31748], [279, 187, -12016, 30483], [0, 0, -16303, 28423], [0, 0, -8521, 31640], [-79, 9, -12660, 30222], [0, 0, -16449, 28339], [0, 0, -8600, 31618]] },
    // x221_seal_0_1 pinch
    HandFit { centre: [-0.0281740, 0.0000000, 0.1117791], offset: [0.0517234, 0.0523741, 0.0159386], axes: [3, 2, 1], mirror: 1,
        joints: [[4427, -5250, -3421, 31856], [0, 0, -3753, 32551], [0, 0, -2810, 32646], [-37, -10, -8424, 31666], [0, 0, -12438, 30314], [0, 0, -5977, 32217], [-272, -114, -15244, 29003], [0, 0, -20941, 25202], [0, 0, -10443, 31058], [0, 0, -14186, 29537], [0, 0, -18765, 26862], [0, 0, -9687, 31302], [-103, -32, -13867, 29688], [0, 0, -17822, 27496], [0, 0, -9265, 31430]] },
    // x222_lid_0_1 pinch
    HandFit { centre: [0.0000000, 0.0000000, 0.0105004], offset: [0.0458325, 0.0509469, 0.0184873], axes: [-2, 3, 1], mirror: 0,
        joints: [[5063, -3173, -4683, 31876], [0, 0, -4618, 32440], [0, 0, -2976, 32632], [4, 3, -8576, 31625], [0, 0, -14478, 29395], [0, 0, -7382, 31925], [111, 58, -10473, 31048], [0, 0, -14881, 29193], [0, 0, -7705, 31848], [42, 48, -12355, 30348], [0, 0, -16208, 28478], [0, 0, -8449, 31659], [-214, -81, -13160, 30007], [0, 0, -16703, 28190], [0, 0, -8723, 31585]] },
    // x223_food_0_2 palm
    HandFit { centre: [-0.0033352, -0.0009239, 0.0185000], offset: [0.0232733, 0.0332140, 0.0138933], axes: [2, -3, 1], mirror: 1,
        joints: [[366, -154, -5563, 32289], [0, 0, -6047, 32204], [0, 0, -1973, 32708], [233, -238, -2945, 32633], [0, 0, -7569, 31881], [0, 0, -3485, 32581], [78, 242, -3284, 32601], [0, 0, -7576, 31879], [0, 0, -3474, 32582], [-128, -8, -3037, 32626], [0, 0, -7014, 32008], [0, 0, -3247, 32606], [-203, 495, -2747, 32647], [0, 0, -6601, 32095], [0, 0, -3109, 32619]] },
    // x223_seal_0_1 pinch
    HandFit { centre: [0.0000000, 0.0000000, 0.0844472], offset: [0.0474087, 0.0496273, 0.0220061], axes: [3, 2, 1], mirror: 1,
        joints: [[4479, -4921, -2927, 31951], [0, 0, -3437, 32586], [0, 0, -2735, 32653], [40, 29, -6380, 32140], [0, 0, -13684, 29773], [0, 0, -7027, 32005], [126, 77, -8555, 31630], [0, 0, -14383, 29441], [0, 0, -7539, 31888], [316, 81, -11956, 30506], [0, 0, -16147, 28512], [0, 0, -8418, 31667], [35, 40, -12729, 30194], [0, 0, -16577, 28265], [0, 0, -8671, 31599]] },
    // x224_food_0_2 palm
    HandFit { centre: [-0.0033352, -0.0009239, 0.0185000], offset: [0.0232733, 0.0332140, 0.0138933], axes: [2, -3, 1], mirror: 1,
        joints: [[366, -154, -5563, 32289], [0, 0, -6047, 32204], [0, 0, -1973, 32708], [233, -238, -2945, 32633], [0, 0, -7569, 31881], [0, 0, -3485, 32581], [78, 242, -3284, 32601], [0, 0, -7576, 31879], [0, 0, -3474, 32582], [-128, -8, -3037, 32626], [0, 0, -7014, 32008], [0, 0, -3247, 32606], [-203, 495, -2747, 32647], [0, 0, -6601, 32095], [0, 0, -3109, 32619]] },
    // x224_seal_0_1 pinch
    HandFit { centre: [0.0000000, 0.0000000, 0.0844472], offset: [0.0474087, 0.0496273, 0.0220061], axes: [3, 2, 1], mirror: 1,
        joints: [[4479, -4921, -2927, 31951], [0, 0, -3437, 32586], [0, 0, -2735, 32653], [40, 29, -6380, 32140], [0, 0, -13684, 29773], [0, 0, -7027, 32005], [126, 77, -8555, 31630], [0, 0, -14383, 29441], [0, 0, -7539, 31888], [316, 81, -11956, 30506], [0, 0, -16147, 28512], [0, 0, -8418, 31667], [35, 40, -12729, 30194], [0, 0, -16577, 28265], [0, 0, -8671, 31599]] },
    // x225_food_0_2 palm
    HandFit { centre: [0.0005899, 0.0002618, 0.0765002], offset: [0.0210238, 0.0171233, 0.0000673], axes: [2, -3, 1], mirror: 1,
        joints: [[4680, -5985, -5254, 31438], [0, 0, -12579, 30256], [0, 0, -3589, 32570], [411, -154, -6337, 32145], [0, 0, -10106, 31170], [0, 0, -4540, 32451], [194, 358, -6227, 32167], [0, 0, -9976, 31212], [0, 0, -4471, 32461], [-17, 264, -5184, 32353], [0, 0, -8973, 31514], [0, 0, -4083, 32512], [-171, 706, -4398, 32462], [0, 0, -8259, 31709], [0, 0, -3835, 32542]] },
    // x225_seal_0_1 pinch
    HandFit { centre: [0.0000000, 0.0000000, 0.0844472], offset: [0.0474087, 0.0496273, 0.0220061], axes: [3, 2, 1], mirror: 1,
        joints: [[4479, -4921, -2927, 31951], [0, 0, -3437, 32586], [0, 0, -2735, 32653], [40, 29, -6380, 32140], [0, 0, -13684, 29773], [0, 0, -7027, 32005], [126, 77, -8555, 31630], [0, 0, -14383, 29441], [0, 0, -7539, 31888], [316, 81, -11956, 30506], [0, 0, -16147, 28512], [0, 0, -8418, 31667], [35, 40, -12729, 30194], [0, 0, -16577, 28265], [0, 0, -8671, 31599]] },
    // x226_seal_0_3 tray
    HandFit { centre: [0.0000000, -0.0157500, 0.0760000], offset: [0.0364761, 0.0288110, -0.0034794], axes: [-3, 1, 2], mirror: 0,
        joints: [[971, 1237, 5166, 32319], [0, 0, -3599, 32569], [0, 0, -1697, 32723], [56, -606, -3409, 32584], [0, 0, -6158, 32183], [0, 0, -2953, 32634], [80, 110, -4109, 32508], [0, 0, -6415, 32133], [0, 0, -2996, 32630], [11, 366, -3006, 32627], [0, 0, -5919, 32228], [0, 0, -2872, 32641], [-57, 880, -2498, 32660], [0, 0, -5715, 32265], [0, 0, -2841, 32644]] },
    // z061_1 bar
    HandFit { centre: [-0.0287646, 0.0001337, 0.0116195], offset: [0.0330911, 0.0372672, 0.0062739], axes: [3, 2, 1], mirror: 1,
        joints: [[-2058, -5570, 766, 32215], [0, 0, -13583, 29819], [0, 0, -14389, 29439], [-47, -19, -9514, 31355], [0, 0, -16056, 28564], [0, 0, -8590, 31621], [-81, -64, -9594, 31331], [0, 0, -17289, 27835], [0, 0, -9189, 31452], [-881, -794, -6888, 32013], [0, 0, -16715, 28183], [0, 0, -9068, 31487], [-1619, -321, -9940, 31179], [0, 0, 23418, -22919], [0, 0, -12807, 30161]] },
    // z061_2 pinch
    HandFit { centre: [-0.0457646, 0.0000381, 0.0116177], offset: [0.0567423, 0.0533832, 0.0226392], axes: [3, 2, 1], mirror: 1,
        joints: [[4403, -4607, -2002, 32079], [0, 0, -2931, 32636], [0, 0, -2471, 32674], [198, 70, -5742, 32259], [0, 0, -14564, 29352], [0, 0, -7397, 31921], [350, 455, -13577, 29816], [0, 0, -20772, 25342], [0, 0, -10783, 30942], [-149, -244, -12230, 30398], [0, 0, -18434, 27090], [0, 0, -9751, 31283], [-140, -50, -13095, 30036], [0, 0, -17633, 27618], [0, 0, -9204, 31448]] },
    // z080_1 round
    HandFit { centre: [-0.0102281, 0.0000100, 0.0340422], offset: [0.0411252, 0.0234379, 0.0085682], axes: [1, -2, 3], mirror: 1,
        joints: [[-5084, -12285, -2972, 29801], [0, 0, -12062, 30466], [0, 0, -6649, 32085], [-133, -80, -9831, 31257], [0, 0, -15638, 28794], [0, 0, -8093, 31752], [5, -189, -10210, 31135], [0, 0, -15588, 28822], [0, 0, -8090, 31753], [-119, -29, -9619, 31323], [0, 0, -15140, 29060], [0, 0, -7964, 31784], [71, 24, -11723, 30598], [0, 0, -16306, 28422], [0, 0, -8496, 31646]] },
    // z080_2 round
    HandFit { centre: [-0.0207281, 0.0000976, 0.0338521], offset: [0.0194294, 0.0311570, 0.0079348], axes: [1, -2, 3], mirror: 1,
        joints: [[-4333, 280, 526, 32474], [0, 0, -13390, 29906], [0, 0, -14565, 29352], [-1902, -1057, -11269, 30691], [0, 0, -18938, 26740], [0, 0, -10703, 30970], [-34, -29, -9678, 31305], [0, 0, -19331, 26457], [0, 0, -10605, 31003], [911, 671, -9417, 31364], [0, 0, -18366, 27136], [0, 0, -10237, 31127], [1275, 619, -9267, 31397], [0, 0, -18705, 26904], [0, 0, -10281, 31112]] },
    // z081_1 tray
    HandFit { centre: [0.0296065, -0.0001084, 0.0034115], offset: [0.0291059, 0.0361534, -0.0182864], axes: [3, 2, 1], mirror: 0,
        joints: [[3740, -2930, 3115, 32271], [0, 0, -3455, 32584], [0, 0, -1705, 32723], [131, -463, -4010, 32517], [0, 0, -6290, 32158], [0, 0, -2931, 32636], [-163, -408, -5062, 32371], [0, 0, -6802, 32053], [0, 0, -3040, 32626], [-23, 239, -4420, 32467], [0, 0, -6481, 32120], [0, 0, -2979, 32631], [-46, 947, -3517, 32564], [0, 0, -6131, 32188], [0, 0, -2955, 32634]] },
    // z081_2 tray
    HandFit { centre: [0.0572472, -0.0001084, 0.0034123], offset: [0.0235287, 0.0350290, -0.0050563], axes: [3, 2, 1], mirror: 0,
        joints: [[3525, -4677, 1200, 32217], [0, 0, -4090, 32511], [0, 0, -1798, 32718], [544, 314, -4476, 32454], [0, 0, -6785, 32057], [0, 0, -3110, 32619], [-53, -177, -4128, 32505], [0, 0, -6725, 32069], [0, 0, -3089, 32621], [-18, 263, -3442, 32585], [0, 0, -6307, 32154], [0, 0, -2975, 32632], [-291, 402, -3202, 32606], [0, 0, -6271, 32161], [0, 0, -3057, 32624]] },
    // z082_1 tray
    HandFit { centre: [0.0295988, -0.0001084, 0.0034116], offset: [0.0288523, 0.0353950, -0.0176077], axes: [3, 2, 1], mirror: 0,
        joints: [[3710, -2354, 3475, 32285], [0, 0, -3417, 32588], [0, 0, -1750, 32720], [130, -465, -4058, 32511], [0, 0, -6283, 32159], [0, 0, -2927, 32636], [-166, -426, -5190, 32350], [0, 0, -6810, 32051], [0, 0, -3033, 32626], [-21, 240, -4506, 32455], [0, 0, -6422, 32131], [0, 0, -2938, 32635], [-67, 913, -3495, 32567], [0, 0, -5933, 32225], [0, 0, -2834, 32644]] },
    // z082_2 tray
    HandFit { centre: [0.0572485, -0.0001084, 0.0034123], offset: [0.0235288, 0.0350293, -0.0050547], axes: [3, 2, 1], mirror: 0,
        joints: [[3525, -4677, 1200, 32217], [0, 0, -4090, 32511], [0, 0, -1798, 32718], [544, 314, -4476, 32454], [0, 0, -6785, 32057], [0, 0, -3110, 32619], [-53, -177, -4128, 32505], [0, 0, -6725, 32069], [0, 0, -3089, 32621], [-18, 263, -3442, 32585], [0, 0, -6307, 32154], [0, 0, -2975, 32632], [-291, 402, -3202, 32606], [0, 0, -6271, 32161], [0, 0, -3057, 32624]] },
    // z083_1 tray
    HandFit { centre: [0.0296208, -0.0001084, 0.0034116], offset: [0.0289862, 0.0366609, -0.0168421], axes: [3, 2, 1], mirror: 0,
        joints: [[3707, -2975, 3337, 32248], [0, 0, -3343, 32596], [0, 0, -1711, 32722], [76, -518, -3927, 32527], [0, 0, -6287, 32158], [0, 0, -2932, 32636], [-161, -412, -5019, 32377], [0, 0, -6858, 32041], [0, 0, -3075, 32622], [-19, 243, -4396, 32470], [0, 0, -6560, 32104], [0, 0, -3030, 32627], [-47, 946, -3501, 32566], [0, 0, -6201, 32175], [0, 0, -2992, 32630]] },
    // z083_2 tray
    HandFit { centre: [0.0572481, -0.0001084, 0.0034123], offset: [0.0232287, 0.0344040, -0.0043753], axes: [3, 2, 1], mirror: 0,
        joints: [[3737, -4873, 1207, 32164], [0, 0, -4042, 32517], [0, 0, -1739, 32721], [629, 398, -4816, 32403], [0, 0, -6792, 32055], [0, 0, -3102, 32620], [-22, -51, -4456, 32463], [0, 0, -6661, 32083], [0, 0, -3051, 32625], [-19, 265, -3758, 32550], [0, 0, -6267, 32162], [0, 0, -2942, 32635], [-222, 509, -3590, 32565], [0, 0, -6237, 32168], [0, 0, -3004, 32629]] },
    // z084_1 bar
    HandFit { centre: [-0.0281891, 0.0012926, 0.0210000], offset: [0.0460991, 0.0374741, 0.0115314], axes: [3, 2, 1], mirror: 1,
        joints: [[-2079, -9885, -2510, 31070], [0, 0, -12417, 30323], [0, 0, -8497, 31646], [97, 63, -8447, 31659], [0, 0, -14931, 29168], [0, 0, -7709, 31847], [43, 27, -9285, 31424], [0, 0, -15413, 28916], [0, 0, -7970, 31783], [-207, -132, -7781, 31829], [0, 0, -14271, 29496], [0, 0, -7483, 31901], [-498, -303, -7013, 32002], [0, 0, -13854, 29694], [0, 0, -7341, 31934]] },
    // z084_2 pinch
    HandFit { centre: [-0.0466891, 0.0018386, 0.0199765], offset: [0.0475904, 0.0540998, 0.0335619], axes: [3, 2, 1], mirror: 1,
        joints: [[4820, -3984, -216, 32164], [0, 0, -1968, 32708], [0, 0, -2335, 32684], [199, 126, -5789, 32251], [0, 0, -13093, 30038], [0, 0, -6659, 32083], [981, 925, -10484, 31015], [0, 0, -15371, 28938], [0, 0, -7973, 31782], [750, 522, -11487, 30674], [0, 0, -16075, 28553], [0, 0, -8429, 31664], [462, 294, -11863, 30539], [0, 0, -16479, 28322], [0, 0, -8680, 31597]] },
    // z086_1 pinch
    HandFit { centre: [-0.0228428, 0.0000000, 0.0076200], offset: [0.0499851, 0.0376181, 0.0089670], axes: [-2, 3, 1], mirror: 2,
        joints: [[3874, -1238, -1397, 32484], [0, 0, -3511, 32578], [0, 0, -5262, 32342], [-148, -268, -6135, 32186], [0, 0, -10690, 30974], [0, 0, -5562, 32291], [-799, -808, -8253, 31690], [0, 0, -9608, 31327], [0, 0, -4811, 32412], [710, 122, -16614, 28233], [0, 0, -19784, 26120], [0, 0, -10389, 31076], [-1502, -285, -12182, 30380], [0, 0, -19021, 26681], [0, 0, -10007, 31202]] },
    // z086_2 pinch
    HandFit { centre: [-0.0468428, 0.0000000, 0.0076200], offset: [0.0542819, 0.0590236, 0.0164816], axes: [-2, 3, 1], mirror: 2,
        joints: [[4443, -5141, -1561, 32017], [0, 0, -3172, 32613], [0, 0, -3139, 32616], [249, 228, -5127, 32362], [0, 0, -13756, 29740], [0, 0, -7168, 31973], [-81, -39, -13469, 29871], [0, 0, -20528, 25540], [0, 0, -10472, 31049], [-28, -2, -13648, 29790], [0, 0, -18544, 27014], [0, 0, -9723, 31291], [27, 13, -13561, 29829], [0, 0, -17727, 27558], [0, 0, -9247, 31435]] },
    // z087_1 pinch
    HandFit { centre: [-0.0228428, 0.0000000, 0.0076200], offset: [0.0499851, 0.0376181, 0.0089670], axes: [-2, 3, 1], mirror: 2,
        joints: [[3874, -1238, -1397, 32484], [0, 0, -3511, 32578], [0, 0, -5262, 32342], [-148, -268, -6135, 32186], [0, 0, -10690, 30974], [0, 0, -5562, 32291], [-799, -808, -8253, 31690], [0, 0, -9608, 31327], [0, 0, -4811, 32412], [710, 122, -16614, 28233], [0, 0, -19784, 26120], [0, 0, -10389, 31076], [-1502, -285, -12182, 30380], [0, 0, -19021, 26681], [0, 0, -10007, 31202]] },
    // z087_2 pinch
    HandFit { centre: [-0.0468428, 0.0000000, 0.0076200], offset: [0.0542819, 0.0590236, 0.0164816], axes: [-2, 3, 1], mirror: 2,
        joints: [[4443, -5141, -1561, 32017], [0, 0, -3172, 32613], [0, 0, -3139, 32616], [249, 228, -5127, 32362], [0, 0, -13756, 29740], [0, 0, -7168, 31973], [-81, -39, -13469, 29871], [0, 0, -20528, 25540], [0, 0, -10472, 31049], [-28, -2, -13648, 29790], [0, 0, -18544, 27014], [0, 0, -9723, 31291], [27, 13, -13561, 29829], [0, 0, -17727, 27558], [0, 0, -9247, 31435]] },
    // z090_1 palm
    HandFit { centre: [-0.0236885, 0.0002527, 0.0017402], offset: [0.0215313, 0.0297895, 0.0006016], axes: [2, -3, 1], mirror: 1,
        joints: [[3270, -2953, -1667, 32427], [0, 0, -5576, 32289], [0, 0, -1573, 32729], [87, -462, -2423, 32674], [0, 0, -5485, 32305], [0, 0, -2569, 32666], [36, 133, -2436, 32676], [0, 0, -5571, 32290], [0, 0, -2626, 32662], [-12, 267, -2062, 32701], [0, 0, -5342, 32329], [0, 0, -2583, 32665], [-120, 678, -2107, 32692], [0, 0, -5394, 32320], [0, 0, -2666, 32658]] },
    // z090_2 palm
    HandFit { centre: [-0.0496885, -0.0037535, 0.0017402], offset: [0.0188890, 0.0327497, 0.0065279], axes: [2, -3, 1], mirror: 1,
        joints: [[3252, -1990, -2140, 32474], [0, 0, -4961, 32389], [0, 0, -1677, 32724], [10, -751, -3530, 32568], [0, 0, -7088, 31991], [0, 0, -3260, 32604], [94, 225, -3693, 32557], [0, 0, -7131, 31982], [0, 0, -3270, 32603], [-2, 289, -3229, 32606], [0, 0, -6642, 32087], [0, 0, -3111, 32619], [-124, 714, -3064, 32615], [0, 0, -6416, 32133], [0, 0, -3074, 32622]] },
    // z093_1 bar
    HandFit { centre: [-0.0331975, -0.0000019, 0.0224577], offset: [0.0418866, 0.0471585, 0.0205134], axes: [3, 2, 1], mirror: 1,
        joints: [[-236, -7228, -2074, 31892], [0, 0, -13588, 29817], [0, 0, -8949, 31521], [163, 124, -5992, 32214], [0, 0, -12924, 30110], [0, 0, -6917, 32029], [39, 31, -7349, 31932], [0, 0, -13710, 29761], [0, 0, -7259, 31953], [456, 558, -6560, 32096], [0, 0, -13376, 29912], [0, 0, -7261, 31952], [243, 200, -7823, 31818], [0, 0, -14354, 29456], [0, 0, -7668, 31857]] },
    // z093_2 bar
    HandFit { centre: [-0.0599715, 0.0000930, 0.0220151], offset: [0.0447130, 0.0350549, -0.0079790], axes: [3, 2, 1], mirror: 1,
        joints: [[-4422, -7526, -2694, 31468], [0, 0, -13160, 30008], [0, 0, -9381, 31395], [19, 14, -8528, 31638], [0, 0, -14475, 29397], [0, 0, -7554, 31884], [5, 2, -9240, 31437], [0, 0, -15273, 28990], [0, 0, -7995, 31777], [480, 383, -8078, 31750], [0, 0, -14733, 29268], [0, 0, -7859, 31811], [138, 121, -8683, 31595], [0, 0, -15411, 28917], [0, 0, -8184, 31729]] },
    // z094_1 bar
    HandFit { centre: [-0.0329891, -0.0000019, 0.0224577], offset: [0.0418512, 0.0471898, 0.0183243], axes: [3, 2, 1], mirror: 1,
        joints: [[-463, -7087, -2056, 31922], [0, 0, -13586, 29818], [0, 0, -9232, 31440], [180, 133, -5862, 32238], [0, 0, -13066, 30049], [0, 0, -7012, 32008], [-4, -3, -7131, 31982], [0, 0, -13830, 29705], [0, 0, -7349, 31932], [688, 652, -6202, 32161], [0, 0, -13279, 29956], [0, 0, -7219, 31962], [200, 183, -7252, 31953], [0, 0, -14106, 29575], [0, 0, -7551, 31885]] },
    // z094_2 bar
    HandFit { centre: [-0.0599851, 0.0000930, 0.0220151], offset: [0.0450323, 0.0343562, -0.0078122], axes: [3, 2, 1], mirror: 1,
        joints: [[-3348, -8504, -2614, 31358], [0, 0, -13148, 30013], [0, 0, -9077, 31485], [80, 21, -8534, 31636], [0, 0, -14676, 29297], [0, 0, -7703, 31849], [10, 5, -9283, 31425], [0, 0, -15384, 28931], [0, 0, -8092, 31752], [415, 345, -8168, 31728], [0, 0, -14790, 29239], [0, 0, -7994, 31777], [133, 78, -8846, 31550], [0, 0, -15502, 28868], [0, 0, -8240, 31714]] },
    // z095_1 bar
    HandFit { centre: [-0.0331975, -0.0000019, 0.0214577], offset: [0.0408612, 0.0471539, 0.0211667], axes: [3, 2, 1], mirror: 1,
        joints: [[-23, -7330, -2054, 31870], [0, 0, -13588, 29817], [0, 0, -8816, 31559], [171, 122, -5852, 32240], [0, 0, -13099, 30035], [0, 0, -7016, 32007], [3, 3, -7126, 31983], [0, 0, -13986, 29632], [0, 0, -7465, 31905], [486, 538, -6427, 32122], [0, 0, -13665, 29782], [0, 0, -7457, 31907], [331, 245, -7867, 31806], [0, 0, -14677, 29296], [0, 0, -7868, 31808]] },
    // z095_2 bar
    HandFit { centre: [-0.0601975, 0.0000930, 0.0210151], offset: [0.0430232, 0.0381026, -0.0073856], axes: [3, 2, 1], mirror: 1,
        joints: [[-2163, -8394, -2682, 31486], [0, 0, -13584, 29819], [0, 0, -9090, 31481], [81, 80, -7723, 31844], [0, 0, -14324, 29470], [0, 0, -7560, 31883], [2, 1, -8724, 31584], [0, 0, -14985, 29140], [0, 0, -7894, 31802], [438, 461, -7776, 31825], [0, 0, -14406, 29430], [0, 0, -7711, 31847], [233, 182, -8557, 31629], [0, 0, -15244, 29005], [0, 0, -8120, 31745]] },
    // z096_1 bar
    HandFit { centre: [-0.0331975, -0.0000019, 0.0214665], offset: [0.0407177, 0.0472503, 0.0209262], axes: [3, 2, 1], mirror: 1,
        joints: [[-17, -7284, -2065, 31880], [0, 0, -13588, 29817], [0, 0, -8880, 31541], [180, 137, -5802, 32248], [0, 0, -13106, 30032], [0, 0, -7082, 31992], [9, 8, -7208, 31964], [0, 0, -13866, 29689], [0, 0, -7400, 31920], [525, 556, -6621, 32082], [0, 0, -13401, 29901], [0, 0, -7301, 31943], [301, 263, -7868, 31806], [0, 0, -14468, 29400], [0, 0, -7770, 31832]] },
    // z096_2 bar
    HandFit { centre: [-0.0601975, 0.0000930, 0.0210151], offset: [0.0432088, 0.0353311, -0.0081712], axes: [3, 2, 1], mirror: 1,
        joints: [[-3651, -7819, -2436, 31516], [0, 0, -13578, 29821], [0, 0, -7870, 31808], [78, 53, -8202, 31724], [0, 0, -14756, 29256], [0, 0, -7775, 31831], [0, 0, -9049, 31493], [0, 0, -15416, 28914], [0, 0, -8107, 31748], [745, 530, -8060, 31747], [0, 0, -14847, 29210], [0, 0, -7931, 31793], [221, 183, -8549, 31631], [0, 0, -15515, 28861], [0, 0, -8273, 31705]] },
    // z101_1 tray
    HandFit { centre: [0.0296103, -0.0000194, 0.0035280], offset: [0.0278125, 0.0360494, -0.0218032], axes: [3, 2, 1], mirror: 0,
        joints: [[3480, -2962, 3408, 32267], [0, 0, -3748, 32552], [0, 0, -1790, 32718], [235, -233, -4225, 32492], [0, 0, -6313, 32153], [0, 0, -2910, 32638], [-125, -334, -4797, 32412], [0, 0, -6652, 32085], [0, 0, -2996, 32630], [-19, 246, -4148, 32502], [0, 0, -6364, 32143], [0, 0, -2953, 32634], [-45, 939, -3258, 32591], [0, 0, -5995, 32214], [0, 0, -2902, 32638]] },
    // z101_2 tray
    HandFit { centre: [0.0572604, -0.0000194, 0.0035280], offset: [0.0235167, 0.0347985, -0.0044141], axes: [3, 2, 1], mirror: 0,
        joints: [[3487, -4500, 1592, 32229], [0, 0, -4003, 32522], [0, 0, -1808, 32717], [614, 387, -4628, 32430], [0, 0, -6759, 32062], [0, 0, -3096, 32620], [28, 31, -4251, 32490], [0, 0, -6644, 32086], [0, 0, -3055, 32624], [-18, 266, -3623, 32565], [0, 0, -6249, 32166], [0, 0, -2940, 32635], [-229, 493, -3492, 32576], [0, 0, -6215, 32172], [0, 0, -2997, 32630]] },
    // z133_1 pack
    HandFit { centre: [-0.0667878, -0.0003700, -0.0556500], offset: [0.0293640, 0.0332735, -0.0094208], axes: [2, 1, 3], mirror: 1,
        joints: [[6607, -7873, -4723, 30753], [0, 0, -11746, 30589], [0, 0, -3441, 32586], [177, 190, 1652, 32724], [0, 0, -5870, 32237], [0, 0, -3290, 32601], [-4, -18, 885, 32755], [0, 0, -6081, 32198], [0, 0, -3423, 32588], [-119, -200, 865, 32755], [0, 0, -6089, 32196], [0, 0, -3492, 32580], [-168, -445, -2352, 32679], [0, 0, -7771, 31832], [0, 0, -4239, 32492]] },
    // z133_2 pack
    HandFit { centre: [-0.0667878, -0.0003700, -0.0556500], offset: [0.0293640, 0.0332735, -0.0094208], axes: [2, 1, 3], mirror: 1,
        joints: [[6607, -7873, -4723, 30753], [0, 0, -11746, 30589], [0, 0, -3441, 32586], [177, 190, 1652, 32724], [0, 0, -5870, 32237], [0, 0, -3290, 32601], [-4, -18, 885, 32755], [0, 0, -6081, 32198], [0, 0, -3423, 32588], [-119, -200, 865, 32755], [0, 0, -6089, 32196], [0, 0, -3492, 32580], [-168, -445, -2352, 32679], [0, 0, -7771, 31832], [0, 0, -4239, 32492]] },
    // z134_1 pack
    HandFit { centre: [-0.0667878, -0.0003700, -0.0561900], offset: [0.0293638, 0.0333121, -0.0080479], axes: [2, 1, 3], mirror: 1,
        joints: [[6568, -7842, -4774, 30761], [0, 0, -11728, 30596], [0, 0, -3338, 32596], [176, 191, 1639, 32725], [0, 0, -5847, 32241], [0, 0, -3279, 32603], [-4, -18, 874, 32755], [0, 0, -6062, 32201], [0, 0, -3414, 32589], [-106, -187, 859, 32755], [0, 0, -6075, 32199], [0, 0, -3486, 32581], [-138, -378, -2146, 32694], [0, 0, -7675, 31855], [0, 0, -4203, 32496]] },
    // z134_2 pack
    HandFit { centre: [-0.0667878, -0.0003700, -0.0561900], offset: [0.0293638, 0.0333121, -0.0080479], axes: [2, 1, 3], mirror: 1,
        joints: [[6568, -7842, -4774, 30761], [0, 0, -11728, 30596], [0, 0, -3338, 32596], [176, 191, 1639, 32725], [0, 0, -5847, 32241], [0, 0, -3279, 32603], [-4, -18, 874, 32755], [0, 0, -6062, 32201], [0, 0, -3414, 32589], [-106, -187, 859, 32755], [0, 0, -6075, 32199], [0, 0, -3486, 32581], [-138, -378, -2146, 32694], [0, 0, -7675, 31855], [0, 0, -4203, 32496]] },
    // z135_1 bar
    HandFit { centre: [-0.0425000, 0.0000000, 0.0210000], offset: [0.0198620, 0.0222661, 0.0219741], axes: [3, 1, -2], mirror: 2,
        joints: [[5847, -5566, -12201, 29320], [0, 0, -13560, 29829], [0, 0, -15116, 29072], [6482, 433, -20274, 24908], [0, 0, -18940, 26739], [0, 0, -8766, 31573], [6434, -229, -17222, 27123], [0, 0, -22873, 23463], [0, 0, -12622, 30238], [4438, 949, -9625, 30991], [0, 0, 24956, -21233], [0, 0, -13470, 29870], [2406, -275, -6217, 32081], [0, 0, 25145, -21009], [0, 0, -13116, 30028]] },
    // z135_2 bar
    HandFit { centre: [-0.0425000, 0.0000000, 0.0210000], offset: [0.0193634, 0.0201961, 0.0219992], axes: [3, 1, -2], mirror: 2,
        joints: [[2356, -1843, -13200, 29841], [0, 0, -13556, 29831], [0, 0, -15129, 29065], [6422, 1005, -22403, 23011], [0, 0, -15927, 28636], [0, 0, -10455, 31054], [6496, 171, -19252, 25706], [0, 0, -22797, 23537], [0, 0, -12639, 30231], [3872, 1404, -10638, 30717], [0, 0, 25050, -21123], [0, 0, -13462, 29874], [154, 543, -5662, 32269], [0, 0, 25719, -20303], [0, 0, -12354, 30349]] },
    // z140_1 bar
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.0419310, 0.0295945, 0.0000091], axes: [3, 2, 1], mirror: 1,
        joints: [[-4855, -7420, -364, 31542], [0, 0, -13588, 29817], [0, 0, -12168, 30424], [125, -107, -10570, 31015], [0, 0, -16839, 28109], [0, 0, -8729, 31583], [-433, -250, -10527, 31026], [0, 0, -17780, 27523], [0, 0, -9283, 31424], [-972, -434, -8260, 31691], [0, 0, -17720, 27562], [0, 0, -9529, 31351], [-1040, -218, -11346, 30722], [0, 0, -21782, 24479], [0, 0, -11956, 30508]] },
    // z140_2 pinch
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.0569749, 0.0554618, 0.0319786], axes: [3, 2, 1], mirror: 1,
        joints: [[5057, -3321, -967, 32189], [0, 0, -2297, 32686], [0, 0, -2121, 32698], [156, 102, -5709, 32265], [0, 0, -14863, 29202], [0, 0, -7561, 31883], [1005, 372, -13643, 29773], [0, 0, -21205, 24981], [0, 0, -10796, 30937], [587, 456, -12942, 30094], [0, 0, -19315, 26469], [0, 0, -9973, 31212], [40, 53, -13077, 30044], [0, 0, -18117, 27303], [0, 0, -9436, 31379]] },
    // z141_1 bar
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.0422948, 0.0284784, -0.0004708], axes: [3, 2, 1], mirror: 1,
        joints: [[-3845, -8125, -6, 31510], [0, 0, -13588, 29817], [0, 0, -12297, 30372], [113, 22, -9983, 31209], [0, 0, -17714, 27566], [0, 0, -9336, 31409], [11, -60, -10534, 31028], [0, 0, -17914, 27436], [0, 0, -9364, 31401], [-864, -396, -8446, 31646], [0, 0, -17800, 27510], [0, 0, -9555, 31343], [-993, -214, -11307, 30737], [0, 0, -21687, 24564], [0, 0, -11895, 30532]] },
    // z141_2 pinch
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.0573550, 0.0570012, 0.0314256], axes: [3, 2, 1], mirror: 1,
        joints: [[4831, -4046, -1275, 32130], [0, 0, -2585, 32665], [0, 0, -2106, 32699], [162, 107, -5739, 32260], [0, 0, -14402, 29432], [0, 0, -7278, 31948], [1037, 696, -14068, 29567], [0, 0, -20724, 25381], [0, 0, -10231, 31129], [501, 287, -12569, 30255], [0, 0, -18730, 26886], [0, 0, -9640, 31317], [-8, 34, -12982, 30086], [0, 0, -17835, 27488], [0, 0, -9285, 31424]] },
    // z142_1 bar
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.0421868, 0.0288031, -0.0010116], axes: [3, 2, 1], mirror: 1,
        joints: [[-4023, -7943, -113, 31534], [0, 0, -13588, 29817], [0, 0, -12179, 30419], [-108, -45, -9836, 31256], [0, 0, -17775, 27527], [0, 0, -9367, 31400], [68, 35, -9910, 31232], [0, 0, -18359, 27141], [0, 0, -9740, 31286], [-888, -372, -7929, 31779], [0, 0, -18254, 27212], [0, 0, -9891, 31239], [-1006, -233, -10902, 30883], [0, 0, -21784, 24477], [0, 0, -11960, 30506]] },
    // z142_2 pinch
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.0569749, 0.0554618, 0.0319786], axes: [3, 2, 1], mirror: 1,
        joints: [[5057, -3321, -967, 32189], [0, 0, -2297, 32686], [0, 0, -2121, 32698], [156, 102, -5709, 32265], [0, 0, -14863, 29202], [0, 0, -7561, 31883], [1005, 372, -13643, 29773], [0, 0, -21205, 24981], [0, 0, -10796, 30937], [587, 456, -12942, 30094], [0, 0, -19315, 26469], [0, 0, -9973, 31212], [40, 53, -13077, 30044], [0, 0, -18117, 27303], [0, 0, -9436, 31379]] },
    // z143_1 bar
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.0423809, 0.0284569, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-3698, -8267, -249, 31490], [0, 0, -13588, 29817], [0, 0, -12023, 30481], [108, -164, -10809, 30932], [0, 0, -16892, 28077], [0, 0, -8748, 31578], [-391, -304, -10719, 30960], [0, 0, -17794, 27514], [0, 0, -9275, 31427], [-909, -409, -8508, 31627], [0, 0, -17752, 27542], [0, 0, -9525, 31352], [-1009, -224, -11407, 30700], [0, 0, -21637, 24607], [0, 0, -11856, 30547]] },
    // z143_2 pinch
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.0569749, 0.0554618, 0.0319786], axes: [3, 2, 1], mirror: 1,
        joints: [[5057, -3321, -967, 32189], [0, 0, -2297, 32686], [0, 0, -2121, 32698], [156, 102, -5709, 32265], [0, 0, -14863, 29202], [0, 0, -7561, 31883], [1005, 372, -13643, 29773], [0, 0, -21205, 24981], [0, 0, -10796, 30937], [587, 456, -12942, 30094], [0, 0, -19315, 26469], [0, 0, -9973, 31212], [40, 53, -13077, 30044], [0, 0, -18117, 27303], [0, 0, -9436, 31379]] },
    // z144_1 bar
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.0423406, 0.0284957, 0.0006497], axes: [3, 2, 1], mirror: 1,
        joints: [[-3967, -8121, -31, 31496], [0, 0, -13588, 29817], [0, 0, -12180, 30419], [-152, -70, -10343, 31091], [0, 0, -17332, 27808], [0, 0, -9073, 31486], [152, 96, -10505, 31037], [0, 0, -17898, 27447], [0, 0, -9414, 31385], [-939, -431, -8516, 31624], [0, 0, -17757, 27538], [0, 0, -9486, 31364], [-1068, -240, -11482, 30670], [0, 0, -21628, 24615], [0, 0, -11819, 30561]] },
    // z144_2 pinch
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.0592634, 0.0550396, 0.0266986], axes: [3, 2, 1], mirror: 1,
        joints: [[3865, -3598, -1708, 32294], [0, 0, -2721, 32654], [0, 0, -2319, 32685], [213, 149, -5588, 32286], [0, 0, -15205, 29026], [0, 0, -7927, 31794], [173, 80, -12366, 30343], [0, 0, -21523, 24707], [0, 0, -11238, 30780], [118, 54, -13072, 30046], [0, 0, -18950, 26732], [0, 0, -9861, 31248], [-354, -144, -13661, 29781], [0, 0, -17994, 27384], [0, 0, -9349, 31405]] },
    // z145_1 bar
    HandFit { centre: [-0.0331975, -0.0000019, 0.0214577], offset: [0.0408612, 0.0471539, 0.0211667], axes: [3, 2, 1], mirror: 1,
        joints: [[-23, -7330, -2054, 31870], [0, 0, -13588, 29817], [0, 0, -8816, 31559], [171, 122, -5852, 32240], [0, 0, -13099, 30035], [0, 0, -7016, 32007], [3, 3, -7126, 31983], [0, 0, -13986, 29632], [0, 0, -7465, 31905], [486, 538, -6427, 32122], [0, 0, -13665, 29782], [0, 0, -7457, 31907], [331, 245, -7867, 31806], [0, 0, -14677, 29296], [0, 0, -7868, 31808]] },
    // z145_2 bar
    HandFit { centre: [-0.0601975, 0.0000930, 0.0210151], offset: [0.0430232, 0.0381026, -0.0073856], axes: [3, 2, 1], mirror: 1,
        joints: [[-2163, -8394, -2682, 31486], [0, 0, -13584, 29819], [0, 0, -9090, 31481], [81, 80, -7723, 31844], [0, 0, -14324, 29470], [0, 0, -7560, 31883], [2, 1, -8724, 31584], [0, 0, -14985, 29140], [0, 0, -7894, 31802], [438, 461, -7776, 31825], [0, 0, -14406, 29430], [0, 0, -7711, 31847], [233, 182, -8557, 31629], [0, 0, -15244, 29005], [0, 0, -8120, 31745]] },
    // z146_1 palm
    HandFit { centre: [-0.0136500, 0.0000000, 0.0040001], offset: [0.0230951, 0.0325994, 0.0028933], axes: [2, -3, 1], mirror: 1,
        joints: [[3563, -2914, -480, 32439], [0, 0, -4581, 32445], [0, 0, -1521, 32732], [3, -751, -3091, 32612], [0, 0, -6798, 32054], [0, 0, -3139, 32616], [91, 228, -3157, 32614], [0, 0, -6775, 32059], [0, 0, -3125, 32618], [40, 422, -2531, 32666], [0, 0, -6147, 32185], [0, 0, -2899, 32638], [-51, 823, -2011, 32695], [0, 0, -5706, 32266], [0, 0, -2762, 32650]] },
    // z146_2 palm
    HandFit { centre: [-0.0276500, 0.0000000, 0.0040001], offset: [0.0166558, 0.0335341, 0.0096785], axes: [2, -3, 1], mirror: 1,
        joints: [[1771, -3390, -1797, 32493], [0, 0, -4380, 32473], [0, 0, -1524, 32732], [25, -782, -4566, 32438], [0, 0, -7910, 31798], [0, 0, -3567, 32572], [123, 263, -4558, 32447], [0, 0, -7850, 31813], [0, 0, -3532, 32576], [33, 399, -3406, 32587], [0, 0, -7032, 32004], [0, 0, -3269, 32604], [-89, 778, -2640, 32651], [0, 0, -6468, 32122], [0, 0, -3096, 32620]] },
    // z147_1 bar
    HandFit { centre: [-0.0287646, 0.0001337, 0.0118509], offset: [0.0338018, 0.0364281, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-1223, -5977, 565, 32189], [0, 0, -13588, 29817], [0, 0, -14517, 29375], [-39, -11, -8938, 31524], [0, 0, -16953, 28041], [0, 0, -9024, 31500], [-127, -105, -9415, 31385], [0, 0, -17755, 27540], [0, 0, -9400, 31390], [-1215, -738, -6939, 31992], [0, 0, -17122, 27938], [0, 0, -9172, 31457], [-1727, -401, -10451, 31005], [0, 0, -23132, 23208], [0, 0, -12673, 30217]] },
    // z147_2 pinch
    HandFit { centre: [-0.0457646, 0.0000381, 0.0118509], offset: [0.0559835, 0.0552545, 0.0211057], axes: [3, 2, 1], mirror: 1,
        joints: [[3789, -6581, -2883, 31744], [0, 0, -3292, 32601], [0, 0, -2807, 32647], [183, 101, -5139, 32361], [0, 0, -14641, 29314], [0, 0, -7455, 31908], [-92, -45, -12783, 30171], [0, 0, -21368, 24841], [0, 0, -11113, 30825], [-1, 0, -13314, 29940], [0, 0, -18970, 26717], [0, 0, -9855, 31250], [-118, -38, -13497, 29858], [0, 0, -17902, 27444], [0, 0, -9311, 31416]] },
    // z150_1 bar
    HandFit { centre: [-0.0277599, -0.0000116, 0.0157235], offset: [0.0421699, 0.0288038, -0.0006454], axes: [3, 2, 1], mirror: 1,
        joints: [[-4037, -7952, -78, 31530], [0, 0, -13588, 29817], [0, 0, -12336, 30356], [-155, -71, -10163, 31151], [0, 0, -17431, 27746], [0, 0, -9147, 31464], [126, 66, -10418, 31067], [0, 0, -17924, 27430], [0, 0, -9444, 31377], [-939, -411, -8431, 31647], [0, 0, -17764, 27534], [0, 0, -9511, 31356], [-1019, -218, -11427, 30692], [0, 0, -21702, 24550], [0, 0, -11890, 30534]] },
    // z150_2 pinch
    HandFit { centre: [-0.0442599, 0.0000358, 0.0155868], offset: [0.0569749, 0.0554618, 0.0319786], axes: [3, 2, 1], mirror: 1,
        joints: [[5057, -3321, -967, 32189], [0, 0, -2297, 32686], [0, 0, -2121, 32698], [156, 102, -5709, 32265], [0, 0, -14863, 29202], [0, 0, -7561, 31883], [1005, 372, -13643, 29773], [0, 0, -21205, 24981], [0, 0, -10796, 30937], [587, 456, -12942, 30094], [0, 0, -19315, 26469], [0, 0, -9973, 31212], [40, 53, -13077, 30044], [0, 0, -18117, 27303], [0, 0, -9436, 31379]] },
    // z174_1 bar
    HandFit { centre: [-0.0287646, 0.0001337, 0.0118509], offset: [0.0339426, 0.0360745, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-1107, -6113, 709, 32165], [0, 0, -13588, 29817], [0, 0, -14524, 29372], [-11, 10, -9330, 31411], [0, 0, -16723, 28178], [0, 0, -8921, 31529], [-57, -23, -9642, 31316], [0, 0, -17616, 27629], [0, 0, -9382, 31395], [-1295, -617, -6997, 31979], [0, 0, -17120, 27939], [0, 0, -9313, 31416], [-1606, -405, -10463, 31008], [0, 0, -23078, 23261], [0, 0, -12754, 30183]] },
    // z174_2 pinch
    HandFit { centre: [-0.0457646, 0.0000381, 0.0118509], offset: [0.0563099, 0.0564172, 0.0222322], axes: [3, 2, 1], mirror: 1,
        joints: [[3829, -6244, -2491, 31841], [0, 0, -3168, 32613], [0, 0, -2624, 32662], [169, 133, -5224, 32347], [0, 0, -14263, 29500], [0, 0, -7220, 31962], [-184, -78, -12648, 30227], [0, 0, -21351, 24856], [0, 0, -10966, 30878], [-16, -5, -13230, 29977], [0, 0, -18885, 26777], [0, 0, -9791, 31270], [-150, -48, -13437, 29885], [0, 0, -17818, 27499], [0, 0, -9264, 31430]] },
    // z175_1 bar
    HandFit { centre: [-0.0291040, 0.0001406, 0.0181280], offset: [0.0403392, 0.0355635, 0.0027675], axes: [3, 2, 1], mirror: 1,
        joints: [[-733, -8745, -1976, 31508], [0, 0, -13461, 29874], [0, 0, -9089, 31481], [22, 18, -9437, 31379], [0, 0, -15954, 28621], [0, 0, -8329, 31691], [87, 51, -10141, 31158], [0, 0, -16280, 28436], [0, 0, -8521, 31640], [-178, -104, -8681, 31595], [0, 0, -15009, 29127], [0, 0, -7966, 31784], [-882, -546, -6980, 31998], [0, 0, -13614, 29805], [0, 0, -7347, 31933]] },
    // z175_2 pinch
    HandFit { centre: [-0.0470823, 0.0000661, 0.0181280], offset: [0.0601351, 0.0530879, 0.0223741], axes: [3, 2, 1], mirror: 1,
        joints: [[4987, -3125, -1789, 32184], [0, 0, -3053, 32624], [0, 0, -2977, 32631], [166, 135, -4953, 32390], [0, 0, -16344, 28400], [0, 0, -8337, 31689], [657, 301, -11360, 30726], [0, 0, -22404, 23911], [0, 0, -11553, 30663], [301, 227, -12113, 30443], [0, 0, -19300, 26480], [0, 0, -10038, 31192], [-142, -40, -12893, 30123], [0, 0, -18076, 27330], [0, 0, -9408, 31387]] },
    // z176_1 bar
    HandFit { centre: [-0.0290829, 0.0001406, 0.0181280], offset: [0.0400472, 0.0359133, 0.0028097], axes: [3, 2, 1], mirror: 1,
        joints: [[-1248, -8347, -2071, 31594], [0, 0, -13536, 29841], [0, 0, -8853, 31548], [57, 36, -9481, 31365], [0, 0, -15849, 28679], [0, 0, -8261, 31709], [40, 22, -10130, 31162], [0, 0, -16250, 28454], [0, 0, -8497, 31646], [-182, -108, -8570, 31626], [0, 0, -15049, 29107], [0, 0, -7965, 31784], [-986, -596, -6764, 32041], [0, 0, -13776, 29730], [0, 0, -7361, 31929]] },
    // z176_2 pinch
    HandFit { centre: [-0.0470813, 0.0000661, 0.0181280], offset: [0.0598907, 0.0529894, 0.0211509], axes: [3, 2, 1], mirror: 1,
        joints: [[5007, -3097, -1999, 32172], [0, 0, -3068, 32623], [0, 0, -2726, 32653], [121, 134, -5205, 32350], [0, 0, -16066, 28558], [0, 0, -8104, 31749], [601, 291, -11546, 30658], [0, 0, -22610, 23717], [0, 0, -11555, 30662], [298, 203, -12328, 30357], [0, 0, -19337, 26453], [0, 0, -10049, 31188], [-162, -50, -13035, 30062], [0, 0, -18118, 27303], [0, 0, -9426, 31382]] },
    // z177_1 bar
    HandFit { centre: [-0.0287646, 0.0001337, 0.0118509], offset: [0.0339426, 0.0360745, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-1107, -6113, 709, 32165], [0, 0, -13588, 29817], [0, 0, -14524, 29372], [-11, 10, -9330, 31411], [0, 0, -16723, 28178], [0, 0, -8921, 31529], [-57, -23, -9642, 31316], [0, 0, -17616, 27629], [0, 0, -9382, 31395], [-1295, -617, -6997, 31979], [0, 0, -17120, 27939], [0, 0, -9313, 31416], [-1606, -405, -10463, 31008], [0, 0, -23078, 23261], [0, 0, -12754, 30183]] },
    // z177_2 pinch
    HandFit { centre: [-0.0457646, 0.0000381, 0.0118509], offset: [0.0563099, 0.0564172, 0.0222322], axes: [3, 2, 1], mirror: 1,
        joints: [[3829, -6244, -2491, 31841], [0, 0, -3168, 32613], [0, 0, -2624, 32662], [169, 133, -5224, 32347], [0, 0, -14263, 29500], [0, 0, -7220, 31962], [-184, -78, -12648, 30227], [0, 0, -21351, 24856], [0, 0, -10966, 30878], [-16, -5, -13230, 29977], [0, 0, -18885, 26777], [0, 0, -9791, 31270], [-150, -48, -13437, 29885], [0, 0, -17818, 27499], [0, 0, -9264, 31430]] },
    // z178_1 bar
    HandFit { centre: [-0.0287646, 0.0001337, 0.0118509], offset: [0.0338018, 0.0364281, 0.0020000], axes: [3, 2, 1], mirror: 1,
        joints: [[-1223, -5977, 565, 32189], [0, 0, -13588, 29817], [0, 0, -14517, 29375], [-39, -11, -8938, 31524], [0, 0, -16953, 28041], [0, 0, -9024, 31500], [-127, -105, -9415, 31385], [0, 0, -17755, 27540], [0, 0, -9400, 31390], [-1215, -738, -6939, 31992], [0, 0, -17122, 27938], [0, 0, -9172, 31457], [-1727, -401, -10451, 31005], [0, 0, -23132, 23208], [0, 0, -12673, 30217]] },
    // z178_2 pinch
    HandFit { centre: [-0.0457646, 0.0000381, 0.0118509], offset: [0.0559835, 0.0552545, 0.0211057], axes: [3, 2, 1], mirror: 1,
        joints: [[3789, -6581, -2883, 31744], [0, 0, -3292, 32601], [0, 0, -2807, 32647], [183, 101, -5139, 32361], [0, 0, -14641, 29314], [0, 0, -7455, 31908], [-92, -45, -12783, 30171], [0, 0, -21368, 24841], [0, 0, -11113, 30825], [-1, 0, -13314, 29940], [0, 0, -18970, 26717], [0, 0, -9855, 31250], [-118, -38, -13497, 29858], [0, 0, -17902, 27444], [0, 0, -9311, 31416]] },
    // z179_1 bar
    HandFit { centre: [-0.0277433, 0.0000640, 0.0180130], offset: [0.0546725, 0.0351231, -0.0028792], axes: [3, 1, -2], mirror: 2,
        joints: [[-3689, -11703, -2676, 30264], [0, 0, -11241, 30779], [0, 0, -8276, 31705], [15, 35, -8390, 31675], [0, 0, -14718, 29275], [0, 0, -7575, 31879], [61, 39, -8949, 31521], [0, 0, -15046, 29108], [0, 0, -7751, 31837], [-262, -162, -7500, 31896], [0, 0, -14207, 29527], [0, 0, -7383, 31924], [-365, -210, -7058, 31995], [0, 0, -14062, 29596], [0, 0, -7297, 31944]] },
    // z179_2 pinch
    HandFit { centre: [-0.0438191, -0.0000760, 0.0178785], offset: [0.0467379, 0.0522918, 0.0299206], axes: [3, 1, -2], mirror: 2,
        joints: [[4767, -4450, -700, 32104], [0, 0, -2657, 32659], [0, 0, -3637, 32565], [36, 31, -5956, 32221], [0, 0, -12423, 30321], [0, 0, -6475, 32121], [835, 437, -10421, 31051], [0, 0, -14948, 29159], [0, 0, -7775, 31831], [496, 333, -11669, 30613], [0, 0, -15914, 28643], [0, 0, -8336, 31689], [113, 120, -12109, 30447], [0, 0, -16256, 28450], [0, 0, -8539, 31635]] },
    // z180_1 palm
    HandFit { centre: [-0.0135000, 0.0015000, 0.0042001], offset: [0.0176906, 0.0342187, 0.0005324], axes: [2, -3, 1], mirror: 1,
        joints: [[2420, -867, -1640, 32625], [0, 0, -9437, 31379], [0, 0, -1642, 32726], [-7, -655, -3355, 32588], [0, 0, -7152, 31977], [0, 0, -3271, 32603], [102, 253, -3471, 32582], [0, 0, -7165, 31974], [0, 0, -3278, 32603], [20, 375, -2724, 32651], [0, 0, -6500, 32116], [0, 0, -3055, 32624], [-83, 754, -2352, 32674], [0, 0, -6084, 32197], [0, 0, -2912, 32637]] },
    // z180_2 palm
    HandFit { centre: [-0.0270000, 0.0015000, 0.0042001], offset: [0.0150179, 0.0284626, 0.0034604], axes: [2, -3, 1], mirror: 1,
        joints: [[1784, -1413, -1308, 32662], [0, 0, -8158, 31735], [0, 0, -2335, 32684], [-24, -785, -4582, 32436], [0, 0, -8919, 31530], [0, 0, -4019, 32520], [143, 278, -4851, 32404], [0, 0, -8840, 31552], [0, 0, -3958, 32527], [49, 425, -4045, 32514], [0, 0, -7946, 31789], [0, 0, -3638, 32564], [-80, 830, -3394, 32580], [0, 0, -7313, 31941], [0, 0, -3434, 32587]] },
    // z181_1 palm
    HandFit { centre: [-0.0135000, 0.0015000, 0.0042001], offset: [0.0176906, 0.0342187, 0.0005324], axes: [2, -3, 1], mirror: 1,
        joints: [[2420, -867, -1640, 32625], [0, 0, -9437, 31379], [0, 0, -1642, 32726], [-7, -655, -3355, 32588], [0, 0, -7152, 31977], [0, 0, -3271, 32603], [102, 253, -3471, 32582], [0, 0, -7165, 31974], [0, 0, -3278, 32603], [20, 375, -2724, 32651], [0, 0, -6500, 32116], [0, 0, -3055, 32624], [-83, 754, -2352, 32674], [0, 0, -6084, 32197], [0, 0, -2912, 32637]] },
    // z181_2 palm
    HandFit { centre: [-0.0270000, 0.0015000, 0.0042001], offset: [0.0150179, 0.0284626, 0.0034604], axes: [2, -3, 1], mirror: 1,
        joints: [[1784, -1413, -1308, 32662], [0, 0, -8158, 31735], [0, 0, -2335, 32684], [-24, -785, -4582, 32436], [0, 0, -8919, 31530], [0, 0, -4019, 32520], [143, 278, -4851, 32404], [0, 0, -8840, 31552], [0, 0, -3958, 32527], [49, 425, -4045, 32514], [0, 0, -7946, 31789], [0, 0, -3638, 32564], [-80, 830, -3394, 32580], [0, 0, -7313, 31941], [0, 0, -3434, 32587]] },
    // z182_1 palm
    HandFit { centre: [-0.0135000, 0.0015000, 0.0042001], offset: [0.0176906, 0.0342187, 0.0005324], axes: [2, -3, 1], mirror: 1,
        joints: [[2420, -867, -1640, 32625], [0, 0, -9437, 31379], [0, 0, -1642, 32726], [-7, -655, -3355, 32588], [0, 0, -7152, 31977], [0, 0, -3271, 32603], [102, 253, -3471, 32582], [0, 0, -7165, 31974], [0, 0, -3278, 32603], [20, 375, -2724, 32651], [0, 0, -6500, 32116], [0, 0, -3055, 32624], [-83, 754, -2352, 32674], [0, 0, -6084, 32197], [0, 0, -2912, 32637]] },
    // z182_2 palm
    HandFit { centre: [-0.0270000, 0.0015000, 0.0042001], offset: [0.0150179, 0.0284626, 0.0034604], axes: [2, -3, 1], mirror: 1,
        joints: [[1784, -1413, -1308, 32662], [0, 0, -8158, 31735], [0, 0, -2335, 32684], [-24, -785, -4582, 32436], [0, 0, -8919, 31530], [0, 0, -4019, 32520], [143, 278, -4851, 32404], [0, 0, -8840, 31552], [0, 0, -3958, 32527], [49, 425, -4045, 32514], [0, 0, -7946, 31789], [0, 0, -3638, 32564], [-80, 830, -3394, 32580], [0, 0, -7313, 31941], [0, 0, -3434, 32587]] },
    // z186_1 bar
    HandFit { centre: [-0.0290915, 0.0001406, 0.0181280], offset: [0.0403242, 0.0355378, 0.0025816], axes: [3, 2, 1], mirror: 1,
        joints: [[-780, -8732, -1951, 31512], [0, 0, -13530, 29843], [0, 0, -9054, 31491], [27, 21, -9426, 31382], [0, 0, -15974, 28610], [0, 0, -8339, 31688], [86, 50, -10110, 31168], [0, 0, -16319, 28414], [0, 0, -8535, 31636], [-172, -103, -8611, 31615], [0, 0, -15098, 29081], [0, 0, -7985, 31779], [-960, -586, -6889, 32015], [0, 0, -13808, 29715], [0, 0, -7352, 31931]] },
    // z186_2 pinch
    HandFit { centre: [-0.0470973, 0.0000661, 0.0181280], offset: [0.0605517, 0.0539734, 0.0167535], axes: [3, 2, 1], mirror: 1,
        joints: [[4943, -3236, -2745, 32113], [0, 0, -3383, 32592], [0, 0, -2823, 32645], [75, 116, -5245, 32344], [0, 0, -15791, 28711], [0, 0, -7993, 31777], [-3, -9, -11345, 30740], [0, 0, -22465, 23854], [0, 0, -11401, 30720], [-61, -28, -12815, 30157], [0, 0, -19442, 26376], [0, 0, -10056, 31186], [-142, -45, -13184, 29997], [0, 0, -18121, 27300], [0, 0, -9421, 31383]] },
    // z190_1 bar
    HandFit { centre: [-0.0295934, 0.0001337, 0.0118509], offset: [0.0344337, 0.0340934, 0.0020110], axes: [3, 2, 1], mirror: 1,
        joints: [[-1996, -6650, 2004, 31960], [0, 0, -13588, 29817], [0, 0, -15130, 29065], [-151, -61, -10556, 31020], [0, 0, -15643, 28792], [0, 0, -8174, 31731], [-8, -26, -10637, 30992], [0, 0, -16786, 28141], [0, 0, -8839, 31552], [-988, -525, -8056, 31742], [0, 0, -16309, 28420], [0, 0, -8688, 31594], [-1254, -327, -10782, 30915], [0, 0, -23009, 23330], [0, 0, -12592, 30251]] },
    // z190_2 pinch
    HandFit { centre: [-0.0473582, 0.0000381, 0.0118509], offset: [0.0508004, 0.0554209, 0.0329947], axes: [3, 2, 1], mirror: 1,
        joints: [[3629, -6512, -2623, 31800], [0, 0, -3241, 32606], [0, 0, -2850, 32643], [346, 233, -4857, 32402], [0, 0, -14402, 29432], [0, 0, -7736, 31841], [1206, 288, -12759, 30155], [0, 0, -17147, 27923], [0, 0, -8818, 31558], [339, 385, -11927, 30515], [0, 0, -16046, 28569], [0, 0, -8391, 31674], [106, 101, -12528, 30277], [0, 0, -16389, 28374], [0, 0, -8589, 31621]] },
    // z191_1 palm
    HandFit { centre: [-0.0235934, 0.0001337, 0.0037239], offset: [0.0273030, 0.0344496, -0.0026682], axes: [2, -3, 1], mirror: 1,
        joints: [[5117, -4224, -4261, 31804], [0, 0, -6701, 32075], [0, 0, -1661, 32725], [135, -369, -2556, 32665], [0, 0, -5565, 32291], [0, 0, -2602, 32664], [38, 146, -2792, 32647], [0, 0, -5674, 32272], [0, 0, -2642, 32660], [10, 315, -2275, 32686], [0, 0, -5324, 32332], [0, 0, -2548, 32668], [-121, 611, -2112, 32693], [0, 0, -5225, 32348], [0, 0, -2544, 32668]] },
    // z191_2 palm
    HandFit { centre: [-0.0473582, 0.0000381, 0.0037239], offset: [0.0238280, 0.0310358, 0.0057490], axes: [2, -3, 1], mirror: 1,
        joints: [[4484, -2472, -3424, 32183], [0, 0, -5684, 32270], [0, 0, -1566, 32730], [14, -697, -4204, 32489], [0, 0, -7532, 31890], [0, 0, -3431, 32587], [109, 247, -4222, 32493], [0, 0, -7501, 31897], [0, 0, -3404, 32590], [11, 315, -3379, 32591], [0, 0, -6813, 32051], [0, 0, -3173, 32613], [-160, 633, -2979, 32625], [0, 0, -6393, 32137], [0, 0, -3028, 32627]] },
    // z199_1 bar
    HandFit { centre: [-0.0297420, 0.0000000, 0.0057251], offset: [0.0160155, 0.0406381, 0.0185848], axes: [3, 2, 1], mirror: 1,
        joints: [[10931, -4734, -4059, 30254], [0, 0, -13588, 29817], [0, 0, -12891, 30125], [-1080, 22, -9642, 31298], [0, 0, 23991, -22318], [0, 0, -12887, 30127], [707, 405, -10757, 30940], [0, 0, 24431, -21836], [0, 0, -13119, 30026], [-244, 234, -7878, 31804], [0, 0, -23112, 23227], [0, 0, -12903, 30120], [1029, 382, -9973, 31193], [0, 0, -21438, 24781], [0, 0, -11551, 30663]] },
    // z199_2 pinch
    HandFit { centre: [-0.0470577, 0.0000000, 0.0065844], offset: [0.0523867, 0.0547590, 0.0177888], axes: [3, 2, 1], mirror: 1,
        joints: [[4742, -3867, -3478, 32002], [0, 0, -3984, 32524], [0, 0, -2744, 32652], [204, 102, -7069, 31995], [0, 0, -14282, 29491], [0, 0, -7239, 31957], [-62, -30, -13364, 29918], [0, 0, -19840, 26078], [0, 0, -10176, 31147], [-10, -3, -13428, 29889], [0, 0, -18137, 27289], [0, 0, -9409, 31387], [-130, -42, -13470, 29870], [0, 0, -17370, 27784], [0, 0, -9033, 31497]] },
    // z200_1 palm
    HandFit { centre: [-0.0168711, -0.0019377, 0.0026999], offset: [0.0150063, 0.0278801, 0.0123449], axes: [2, -3, 1], mirror: 1,
        joints: [[2743, -564, -435, 32644], [0, 0, -4591, 32444], [0, 0, -1667, 32725], [8, -752, -3387, 32583], [0, 0, -6970, 32017], [0, 0, -3210, 32609], [93, 227, -3525, 32576], [0, 0, -6987, 32013], [0, 0, -3208, 32610], [0, 289, -3012, 32627], [0, 0, -6440, 32128], [0, 0, -3013, 32628], [-133, 670, -2678, 32650], [0, 0, -6073, 32199], [0, 0, -2891, 32639]] },
    // z200_2 palm
    HandFit { centre: [-0.0337218, -0.0017353, 0.0036935], offset: [0.0082265, 0.0313052, 0.0139387], axes: [2, -3, 1], mirror: 1,
        joints: [[-1058, -853, -4498, 32428], [0, 0, -4130, 32506], [0, 0, -1784, 32718], [222, -594, -4657, 32428], [0, 0, -8128, 31743], [0, 0, -3645, 32564], [131, 262, -4802, 32412], [0, 0, -8068, 31758], [0, 0, -3606, 32568], [37, 401, -3723, 32552], [0, 0, -7262, 31952], [0, 0, -3350, 32595], [-126, 724, -3047, 32617], [0, 0, -6736, 32067], [0, 0, -3188, 32612]] },
    // z217_1 wrap
    HandFit { centre: [0.0000000, 0.0000000, 0.0780000], offset: [0.0454108, 0.0272186, 0.0035038], axes: [2, 1, 3], mirror: 1,
        joints: [[4521, -4549, 3769, 31911], [0, 0, -13587, 29817], [0, 0, 0, 32767], [-40, -16, -9663, 31310], [0, 0, -15713, 28754], [0, 0, -8112, 31747], [40, 23, -10039, 31191], [0, 0, -15936, 28631], [0, 0, -8255, 31710], [-106, -59, -8687, 31594], [0, 0, -15073, 29094], [0, 0, -7899, 31801], [-750, -459, -6818, 32038], [0, 0, -13898, 29674], [0, 0, -7393, 31922]] },
    // z301_1 round
    HandFit { centre: [-0.0250037, 0.0000593, 0.0318404], offset: [0.0367952, 0.0357389, 0.0036839], axes: [1, -2, 3], mirror: 1,
        joints: [[-2248, -11420, -5557, 30122], [0, 0, -6995, 32012], [0, 0, -6083, 32197], [85, 64, -9650, 31314], [0, 0, -14703, 29283], [0, 0, -7261, 31952], [196, -30, -9337, 31408], [0, 0, -14643, 29313], [0, 0, -7267, 31951], [-440, -480, -8969, 31509], [0, 0, -14111, 29573], [0, 0, -7069, 31995], [-640, -377, -11567, 30648], [0, 0, -14932, 29167], [0, 0, -7425, 31915]] },
    // z301_2 round
    HandFit { centre: [-0.0395037, 0.0000526, 0.0319216], offset: [0.0347876, 0.0143409, 0.0099641], axes: [1, -2, 3], mirror: 1,
        joints: [[-4832, -7757, -4167, 31190], [0, 0, -10559, 31019], [0, 0, -11494, 30685], [-1163, -717, -15270, 28959], [0, 0, -18146, 27284], [0, 0, -9081, 31484], [-890, -490, -14408, 29412], [0, 0, -17538, 27678], [0, 0, -8859, 31547], [-1511, -728, -14445, 29363], [0, 0, -16685, 28201], [0, 0, -8499, 31646], [-1614, -531, -19314, 26415], [0, 0, -16106, 28536], [0, 0, -7626, 31867]] },
    // z302_1 round
    HandFit { centre: [-0.0170037, -0.0002287, 0.0348037], offset: [0.0416261, 0.0248770, 0.0072431], axes: [1, -2, 3], mirror: 1,
        joints: [[-4141, -13452, -3446, 29389], [0, 0, -10197, 31140], [0, 0, -5946, 32223], [44, 9, -9565, 31340], [0, 0, -15305, 28973], [0, 0, -7781, 31830], [-108, -41, -9745, 31284], [0, 0, -15523, 28857], [0, 0, -7920, 31795], [-147, -21, -9008, 31504], [0, 0, -15067, 29098], [0, 0, -7746, 31838], [-193, -134, -10831, 30924], [0, 0, -15943, 28627], [0, 0, -8171, 31732]] },
    // z302_2 round
    HandFit { centre: [-0.0275037, 0.0003011, 0.0348013], offset: [0.0261711, 0.0312148, 0.0157829], axes: [1, -2, 3], mirror: 1,
        joints: [[-8481, -3602, 1185, 31422], [0, 0, -13095, 30037], [0, 0, -15130, 29065], [9, -51, -8179, 31730], [0, 0, -15662, 28781], [0, 0, -8296, 31700], [9, 6, -9242, 31437], [0, 0, -16128, 28523], [0, 0, -8512, 31642], [-400, -143, -9005, 31502], [0, 0, -16082, 28549], [0, 0, -8627, 31611], [-273, -102, -11882, 30535], [0, 0, -17064, 27973], [0, 0, -8923, 31529]] },
    // z303_1 bar
    HandFit { centre: [-0.0379880, 0.0001587, 0.0169916], offset: [0.0362486, 0.0431635, 0.0050344], axes: [3, 2, 1], mirror: 1,
        joints: [[-681, -7274, -1897, 31886], [0, 0, -13588, 29817], [0, 0, -9944, 31222], [22, -3, -9317, 31414], [0, 0, -16756, 28159], [0, 0, -8797, 31564], [-121, -223, -9172, 31456], [0, 0, -17091, 27956], [0, 0, -9055, 31491], [-1346, -930, -7057, 31956], [0, 0, -14749, 29260], [0, 0, -8098, 31750], [1902, 1002, -10410, 30995], [0, 0, -17733, 27554], [0, 0, -9437, 31379]] },
    // z303_2 bar
    HandFit { centre: [-0.0619880, 0.0019165, 0.0169594], offset: [0.0321634, 0.0401216, 0.0106134], axes: [3, 2, 1], mirror: 1,
        joints: [[-1400, -5132, -2070, 32266], [0, 0, -13588, 29817], [0, 0, -11769, 30581], [-144, -127, -10817, 30929], [0, 0, -17192, 27895], [0, 0, -9041, 31495], [54, 20, -10557, 31020], [0, 0, -17105, 27948], [0, 0, -9010, 31504], [-375, -87, -8364, 31679], [0, 0, -13460, 29875], [0, 0, -7450, 31909], [-2118, -1058, -8482, 31562], [0, 0, -13988, 29631], [0, 0, -7605, 31872]] },
    // wrapper tear
    HandFit { centre: [0.066, 0.0, 0.014], offset: [0.0537896, 0.0571561, 0.0154699], axes: [3, 2, 1], mirror: 1,
        joints: [[4671, -4613, -3511, 31910], [0, 0, -3847, 32540], [0, 0, -2934, 32635], [-367, -125, -6397, 32134], [0, 0, -13871, 29686], [0, 0, -6995, 32012], [-66, 87, -14901, 29183], [0, 0, -20214, 25789], [0, 0, -10022, 31197], [162, 57, -14017, 29617], [0, 0, -18142, 27286], [0, 0, -9352, 31404], [-164, -55, -13621, 29801], [0, 0, -17325, 27812], [0, 0, -9010, 31504]] },
    // pouch tear
    HandFit { centre: [0.056, 0.0, 0.021], offset: [0.0537896, 0.0571561, 0.0154699], axes: [3, 2, 1], mirror: 1,
        joints: [[4671, -4613, -3511, 31910], [0, 0, -3847, 32540], [0, 0, -2934, 32635], [-367, -125, -6397, 32134], [0, 0, -13871, 29686], [0, 0, -6995, 32012], [-66, 87, -14901, 29183], [0, 0, -20214, 25789], [0, 0, -10022, 31197], [162, 57, -14017, 29617], [0, 0, -18142, 27286], [0, 0, -9352, 31404], [-164, -55, -13621, 29801], [0, 0, -17325, 27812], [0, 0, -9010, 31504]] },
    // Sour Planet pouch
    HandFit { centre: [-0.068, 0.0, 0.021], offset: [0.0350423, 0.0384932, -0.0042813], axes: [2, -3, 1], mirror: 1,
        joints: [[3411, -3153, -522, 32432], [0, 0, -5866, 32238], [0, 0, -1708, 32722], [182, -282, -2575, 32664], [0, 0, -5692, 32269], [0, 0, -2653, 32659], [41, 143, -2604, 32663], [0, 0, -5690, 32269], [0, 0, -2661, 32659], [-14, 256, -2108, 32698], [0, 0, -5315, 32333], [0, 0, -2544, 32668], [-52, 825, -1788, 32708], [0, 0, -5083, 32370], [0, 0, -2481, 32673]] },
    // Moonchies pouch
    HandFit { centre: [-0.046, 0.0, 0.014], offset: [0.0350423, 0.0384932, -0.0042813], axes: [2, -3, 1], mirror: 1,
        joints: [[3411, -3153, -522, 32432], [0, 0, -5866, 32238], [0, 0, -1708, 32722], [182, -282, -2575, 32664], [0, 0, -5692, 32269], [0, 0, -2653, 32659], [41, 143, -2604, 32663], [0, 0, -5690, 32269], [0, 0, -2661, 32659], [-14, 256, -2108, 32698], [0, 0, -5315, 32333], [0, 0, -2544, 32668], [-52, 825, -1788, 32708], [0, 0, -5083, 32370], [0, 0, -2481, 32673]] },
    // Termite gummy pinch at the opening of the pouch
    HandFit { centre: [0.0, 0.0, -0.010], offset: [0.0501211, 0.0527741, 0.0281666], axes: [3, 2, 1], mirror: 1,
        joints: [[4986, -3700, -2215, 32097], [0, 0, -3306, 32600], [0, 0, -2662, 32659], [575, 323, -7455, 31901], [0, 0, -14288, 29488], [0, 0, -7375, 31926], [287, 87, -9634, 31317], [0, 0, -15136, 29061], [0, 0, -7906, 31799], [158, 104, -11926, 30519], [0, 0, -16038, 28574], [0, 0, -8368, 31680], [-162, -46, -12714, 30199], [0, 0, -16195, 28485], [0, 0, -8446, 31660]] },
    // Right-hand tear and left-hand support on the opposite sealed flange
    HandFit { centre: [0.063, 0.0, 0.018], offset: [0.0537896, 0.0571561, 0.0154699], axes: [3, 2, 1], mirror: 1,
        joints: [[4671, -4613, -3511, 31910], [0, 0, -3847, 32540], [0, 0, -2934, 32635], [-367, -125, -6397, 32134], [0, 0, -13871, 29686], [0, 0, -6995, 32012], [-66, 87, -14901, 29183], [0, 0, -20214, 25789], [0, 0, -10022, 31197], [162, 57, -14017, 29617], [0, 0, -18142, 27286], [0, 0, -9352, 31404], [-164, -55, -13621, 29801], [0, 0, -17325, 27812], [0, 0, -9010, 31504]] },
    HandFit { centre: [-0.062, 0.0, 0.018], offset: [0.0350423, 0.0384932, -0.0042813], axes: [2, -3, 1], mirror: 1,
        joints: [[3411, -3153, -522, 32432], [0, 0, -5866, 32238], [0, 0, -1708, 32722], [182, -282, -2575, 32664], [0, 0, -5692, 32269], [0, 0, -2653, 32659], [41, 143, -2604, 32663], [0, 0, -5690, 32269], [0, 0, -2661, 32659], [-14, 256, -2108, 32698], [0, 0, -5315, 32333], [0, 0, -2544, 32668], [-52, 825, -1788, 32708], [0, 0, -5083, 32370], [0, 0, -2481, 32673]] },
    // Hot Roddy cap
    HandFit { centre: [-0.0342500, 0.0010500, 0.0003000], offset: [0.0468284, 0.0527124, 0.0205792], axes: [-2, 3, 1], mirror: 0,
        joints: [[5089, -3066, -4816, 31862], [0, 0, -4813, 32412], [0, 0, -3167, 32614], [65, 19, -8233, 31716], [0, 0, -15189, 29034], [0, 0, -7668, 31857], [315, 61, -11045, 30848], [0, 0, -16204, 28480], [0, 0, -8276, 31705], [93, 62, -12390, 30334], [0, 0, -16567, 28270], [0, 0, -8617, 31614], [-291, -107, -13071, 30045], [0, 0, -16608, 28246], [0, 0, -8651, 31604]] },
    // Soop tear end
    HandFit { centre: [0.0580000, 0.0000000, -0.1285000], offset: [0.0477206, 0.0518743, 0.0212076], axes: [2, 1, 3], mirror: 0,
        joints: [[5222, -2746, -4588, 31903], [0, 0, -4621, 32440], [0, 0, -3047, 32625], [-38, -13, -8555, 31630], [0, 0, -15446, 28898], [0, 0, -7950, 31788], [477, 215, -10477, 31043], [0, 0, -15970, 28612], [0, 0, -8390, 31675], [308, 196, -12185, 30415], [0, 0, -16611, 28245], [0, 0, -8680, 31596], [-1, 33, -12838, 30147], [0, 0, -16746, 28165], [0, 0, -8753, 31576]] },
    // SynthSnack tear end
    HandFit { centre: [0.0688000, 0.0000000, -0.1514000], offset: [0.0477206, 0.0518743, 0.0212076], axes: [2, 1, 3], mirror: 0,
        joints: [[5222, -2746, -4588, 31903], [0, 0, -4621, 32440], [0, 0, -3047, 32625], [-38, -13, -8555, 31630], [0, 0, -15446, 28898], [0, 0, -7950, 31788], [477, 215, -10477, 31043], [0, 0, -15970, 28612], [0, 0, -8390, 31675], [308, 196, -12185, 30415], [0, 0, -16611, 28245], [0, 0, -8680, 31596], [-1, 33, -12838, 30147], [0, 0, -16746, 28165], [0, 0, -8753, 31576]] },
];
