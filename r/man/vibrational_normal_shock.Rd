% Made by r/tools/generate.py. Do not edit.
\name{vibrational_normal_shock}
\alias{vibrational_normal_shock}
\alias{vibrational_normal_shock_f32}
\title{vibrational normal shock}
\description{Tells you the pressure, density and temperature rise across a normal shock when hot molecules can vibrate.}
\usage{
vibrational_normal_shock(gamma, theta_v, mach, temperature)
vibrational_normal_shock_f32(gamma, theta_v, mach, temperature)
}
\arguments{
\item{gamma}{the ratio of specific heats, finite and above 1}
\item{theta_v}{the vibrational temperature in kelvin}
\item{mach}{the Mach number}
\item{temperature}{the static temperature in kelvin}
}
\value{A named vector of numbers: pressure_ratio, density_ratio, temperature_ratio.}
