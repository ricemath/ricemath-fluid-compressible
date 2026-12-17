% Made by r/tools/generate.py. Do not edit.
\name{oblique_shock_sonic_wave_angle}
\alias{oblique_shock_sonic_wave_angle}
\alias{oblique_shock_sonic_wave_angle_f32}
\title{oblique shock sonic wave angle}
\description{Tells you the shock angle at which the flow behind the shock is exactly at Mach 1. A steeper shock gives subsonic flow behind it.}
\usage{
oblique_shock_sonic_wave_angle(gamma, mach)
oblique_shock_sonic_wave_angle_f32(gamma, mach)
}
\arguments{
\item{gamma}{(no unit): the ratio of specific heats of the gas. It is finite and greater than 1. Air is about 1.4.}
\item{mach}{(no unit): the flow speed divided by the speed of sound. It is finite and at least 1.}
}
\value{The shock angle (radian) at which the Mach number after the shock is 1.}
